# svc-template-rust

Rust HTTP service (axum + tokio) with **cargo-watch** hot-reload, routed via
nginx-proxy at `http://svc-template-rust.test`.

> Web counterpart: `web-template-rust`.

## Run

```powershell
../../scripts/run/up.sh proxy     # once
docker compose up -d               # http://svc-template-rust.test
```

First start compiles dependencies (slow); the `cargo-cache` / `target-cache`
volumes make later rebuilds fast. Edit `src/` - cargo-watch reruns.

## Endpoints

| Method | Path          | Response                                       |
| ------ | ------------- | ---------------------------------------------- |
| `GET`  | `/`           | JSON hello envelope (service, hostname)        |
| `GET`  | `/health`     | plain `ok` liveness probe                      |
| `GET`  | `/metrics`    | Prometheus text HTTP counters                  |
| `GET`  | `/static/...` | static files (`static/images/` for pictures)   |

## Layout

```
config/            declarative settings - env vars read and validated here
  app.rs           APP_ENV, APP_DEBUG, BIND_ADDR, PORT, LOG_LEVEL
  database.rs      DATABASE_URL: optional, validated URL
  search.rs        MEILISEARCH_*: optional full-text search
  rate_limit.rs    RATE_LIMIT_*: write-request throttle
  mod.rs           shared env readers and validators
bootstrap/         factories called by src/commands/serve.rs
  routes.rs        route table (controllers + /static) and middleware layers
  server.rs        bind the validated address and serve
  search.rs        optional Meilisearch client + index setup
src/
  commands/        serve (loads config, initializes logging, starts server)
  controllers/     HTTP handlers (root JSON + health + metrics)
  middlewares/     rate_limit.rs + metrics_middleware.rs
  shared/          utility() accessor (response, log, UUID, HTTP), logging,
                   metrics, TLS, events and Meilisearch search
static/            files served from /static (images/ for pictures)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## Environment

`APP_ENV` is `develop`, `staging` or `production` (aliases `dev`/`local`,
`stage`, `prod`; unset means `production`). It selects the default log filter
(`debug` in develop, `info` otherwise) and the debug flag. An explicit
`LOG_LEVEL` or `APP_DEBUG` always wins; a non-empty `RUST_LOG` overrides the
log filter. `src/main.rs` loads `.env` with `dotenvy` for local runs, and
`serve` initializes `env_logger` before the server starts.

## Rate limiting and metrics

Every `POST`, `PUT`, `PATCH` and `DELETE` request passes the in-memory
fixed-window limiter (`src/middlewares/rate_limit.rs`), keyed by client IP;
other methods pass through. Exceeding the limit returns a `429` JSON envelope
before the handler runs.

| Variable                    | Default | Meaning                                             |
| --------------------------- | ------- | --------------------------------------------------- |
| `RATE_LIMIT_REQUESTS`       | `60`    | Writes allowed per IP per window (at least 1)       |
| `RATE_LIMIT_WINDOW_SECONDS` | `60`    | Fixed window length in seconds (at least 1)         |
| `RATE_LIMIT_TRUSTED_HOPS`   | `0`     | Reverse proxies trusted to append `X-Forwarded-For` |

With `RATE_LIMIT_TRUSTED_HOPS=0` the header is ignored and the socket address
is used. The Compose service and `.env.example` set `1` because the LDS nginx
proxy sits in front of the app; trusted entries are read from the right of the
chain. The limiter remembers at most 10,000 keys, pruning expired windows when
full, and lives in this process only - use Redis or another shared store when
running several instances.

`GET /metrics` (`src/controllers/metrics.rs`) returns Prometheus text format
(0.0.4): `app_http_requests_total{method="GET",status="200"}` counted by the
outermost `metrics_middleware` and `app_http_in_flight` for requests currently
being handled. The counters live in `src/shared/metrics.rs` (no extra crate);
add application counters there and emit them from `render()`. The endpoint is
public like `/health`; restrict it at the proxy or scrape
`http://<service>:3000/metrics` on `lds-network` when it must stay private.

## Meilisearch (optional)

Set `MEILISEARCH_URL` and `MEILISEARCH_MASTER_KEY` together to enable full-text
search; startup creates `MEILISEARCH_INDEX` (default `documents`, primary key
`id`) when missing. Handlers take `State<Option<SearchService>>` to reach the
client (`ensure_index`, `index_document`, `delete_document`, `search`). Use the
LDS `meilisearch` profile (`http://meilisearch:7700` on `lds-network`).

`src/shared/events.rs` is a small in-process `EventBus<E>` (tokio broadcast)
for application events without a broker.

## Make your own

Copy into `D:\projects\Rust\my-service`, set `APP_HOST`, `docker compose up -d`.

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092`,
`meilisearch:7700` on `lds-network`.
Add the relevant crate (e.g. `sqlx`, `redis`, `rdkafka`) to `Cargo.toml` and read
its URL in `config/`.

## Test

```powershell
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/rust-dev:1.96 cargo test --lib
```
