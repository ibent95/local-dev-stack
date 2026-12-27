# svc-template-go

Go HTTP service (stdlib `net/http`) with **air** hot-reload, routed via
nginx-proxy at `http://svc-template-go.test`.

## Run

```powershell
# 1) Make sure the stack proxy + DNS are up (once):
../../scripts/run/up.sh proxy

# 2) Start this app:
docker compose up -d         # http://svc-template-go.test
```

Edit `src/`, `config/` or `bootstrap/` — air rebuilds on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  config.go        shared env readers and validators
  app.go           BIND_ADDR, PORT, LOG_LEVEL
  database.go      DATABASE_URL: validated URL (default sqlite URL)
  rate_limit.go    RATE_LIMIT_*: write-request throttle
  search.go        MEILISEARCH_*: optional full-text search
bootstrap/         factories called by src/commands/serve.go
  routes.go        static files, /health, /metrics and the API controller
  server.go        bind the validated address and serve
  search.go        optional Meilisearch client + index setup
src/
  commands/        serve
  controllers/     HTTP handlers (JSON root, health, metrics)
  middlewares/     rate_limit.go + metrics.go
  shared/          utility() accessor (response, log, UUID, HTTP), optional
                   Meilisearch search, EventBus[E], metrics and rate limiter
static/            files served from /static (images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Features

### Rate limiting and metrics

Every `POST`, `PUT`, `PATCH` and `DELETE` passes the in-memory fixed-window
limiter (`src/middlewares/rate_limit.go`): `RATE_LIMIT_REQUESTS` (default 60),
`RATE_LIMIT_WINDOW_SECONDS` (default 60), `RATE_LIMIT_TRUSTED_HOPS` (default 0;
the Compose template sets 1 for the LDS nginx proxy). Exceeding the limit
returns a `429` JSON envelope. `GET /metrics` returns Prometheus text with
`app_http_requests_total{method,status}` and `app_http_in_flight`, counted by
the outermost metrics middleware.

### Meilisearch (optional)

Set `MEILISEARCH_URL` and `MEILISEARCH_MASTER_KEY` together to enable full-text
search; startup creates `MEILISEARCH_INDEX` (default `documents`, primary key
`id`) when missing. Handlers that need the client receive the optional
`*shared.SearchService` from `bootstrap/routes.go` (`EnsureIndex`,
`IndexDocument`, `DeleteDocument`, generic `shared.Search[T]`). Use the LDS
`meilisearch` profile (`http://meilisearch:7700` on `lds-network`).

### Events

`src/shared/events.go` is a small in-process broadcast bus (`EventBus[E]`) for
application events without a broker.

## Tests

```powershell
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/go-dev:1.27 go test ./...
```

## Make your own

1. Copy this folder into `D:\projects\Golang\my-service`.
2. Set `APP_HOST` (e.g. `my-service.test`) in `.env` or the compose file.
3. `docker compose up -d` → `http://my-service.test`.

## Backing services

Reachable by hostname on `lds-network`: `mysql:3306`, `postgres:5432`,
`redis:6379`, `kafka-broker:9092`, `schema-registry:8080`,
`meilisearch:7700`.

## Production image

```powershell
docker build --target prod -t my-service:prod .
```
