# web-template-buffalo

Go + **Buffalo** **web app** (server-rendered HTML via plush templates) with
air hot-reload, routed at `http://web-template-buffalo.test`. The native
(no-framework) Go versions are `web-template-go` / `svc-template-go`.

## Run

```bash
../../scripts/run/up.sh proxy     # once (Windows cmd: ..\..\scripts\run\up.bat proxy)
docker compose up -d              # http://web-template-buffalo.test
```

Edit `actions/`, `templates/` or `static/` — air rebuilds on save.

## Layout

```
main.go            entrypoint: actions.App().Serve()
actions/           Buffalo handlers and app wiring (App, routes, render engine)
  app.go           render engine + routes (/health, /, /static)
  home.go          HomeHandler, HealthHandler
templates/         index.plush.html (plush template, read from disk)
static/            files served from /static (css/)
conf/              (not used — Buffalo takes options in code)
.air.toml          hot reload (go build + restart)
```

Dependencies are installed in `go.mod` / `go.sum`, so the template runs as-is
after `go mod download` (already done by the Dockerfile).

## Configuration

- `APP_ADDR` — bind address (default `0.0.0.0:8080`).
- `APP_ENV` — `development` (default) or `production`.
- `SESSION_SECRET` — cookie signing secret; required in production.
- `APP_HOST`, `TZ` — read by `docker-compose.yml` from `.env`.

## Make your own

Copy into `D:\projects\Golang\my-web`, set `APP_HOST`, `docker compose up -d`.

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092`,
`meilisearch:7700`, `rustfs:9000`, `lldap:3890`, `openldap:389` on
`lds-network`.
