# 08 · Templates

Templates live in `templates/`, named by **role** and **technology**:

- `svc-template-<x>` — an API (returns JSON).
- `web-template-<x>` — a web app with a UI (server-rendered or SPA).

And split **native vs framework**:

- **Native** (language's own web tech): `go` (net/http), `node` (http module),
  `python` (http.server), `java` (Servlet), `php` (plain front controller on
  php-fpm, `web-template-php`); `rust` uses Actix Web 4 for the web template
  and axum for the API template (no stdlib HTTP).
- **Frameworks** (separate templates): `springboot`, `micronaut`, `quarkus`, `vaadin`, `buffalo`, `beego`, `goravel`, `laravelgo`, `laravelrust`, `express`, `flask`,
  `fastapi`, `django`, `laravel`, `symfony`, `slim`, `webman`, `cakephp`, `codeigniter`, `angular`, `react` (+ more as added).

**Web baseline:** `web-template-rust` is the reference for the shared web UI
pattern — a controller-rendered page, SCSS compiled to CSS at build time, one
small vanilla-JS file and a health endpoint. It also demonstrates request and
response contracts and a generated controller → service → repository → model
module, plus selectable SQL/MongoDB, file/database/Redis cache, APP_ENV-aware
logging, an in-memory write rate limiter, Prometheus `/metrics` and local/S3
storage.
The native `web-template-go`, `web-template-python`, `web-template-java` and
`web-template-php` follow this baseline too.

Most ship as a `svc-`+`web-` pair. **Code-included** templates run as-is;
**scaffolded** ones generate the real framework into `./src` via its own CLI on
first use (each template's README has the one-line command).

See `templates/README.md` for the full table and per-template READMEs for run
instructions.
