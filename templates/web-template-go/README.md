# web-template-go

Go **web app** (server-rendered HTML via `html/template`) with air hot-reload,
routed at `http://web-template-go.test`. The API counterpart is
`svc-template-go` (returns JSON).

## Run

```bash
../../scripts/run/up.sh proxy     # once (Windows cmd: ..\..\scripts\run\up.bat proxy)
docker compose up -d              # http://web-template-go.test
```

Edit `src/`, `config/`, `bootstrap/` or `templates/` — air rebuilds on save.

## Layout

```
config/            declarative settings - env vars read and validated here
  config.go        shared env readers and validators
  app.go           BIND_ADDR, PORT, LOG_LEVEL
  database.go      DATABASE_URL: optional, validated URL + migration target
  search.go        MEILISEARCH_*: optional full-text search
  auth.go          AUTH_*: optional authentication selection
  keycloak.go      KEYCLOAK_*: validated OIDC client settings
  cache.go         CACHE_*: file cache used by login sessions
bootstrap/         factories called by src/commands/serve.go
  routes.go        static files, /health, /auth/* and the page controller
  server.go        bind the validated address and serve
  search.go        optional Meilisearch client + index setup
  cache.go         file cache
  keycloak.go      Keycloak provider discovery
migrations/        SQL files applied by `go run . migrate`
src/
  commands/        CLI (serve, migrate), serve wiring
  controllers/     HTTP handlers (page, auth, health)
  shared/          utility() accessor (response, log, UUID, HTTP), optional
                   Meilisearch search, file cache, EventBus[E], Keycloak
                   client and session/page-auth helpers
templates/         index.html (html/template, parsed at startup)
static/            files served from /static (css/, images/)
```

`config/` never opens a connection: it turns env vars into typed values and
exits with the failing variable name when one is invalid.

## CLI

```bash
go run .            # serve (default)
go run . serve
go run . migrate    # apply migrations/*.sql once each
```

`migrate` uses `DATABASE_URL`: `sqlite://data/app.db`, `postgres://...`,
`mysql://...` or `mariadb://...`; MongoDB is rejected with a clear message.
Applied versions are stored in `schema_migrations`.

## Features

### Meilisearch (optional)

Set `MEILISEARCH_URL` and `MEILISEARCH_MASTER_KEY` together to enable full-text
search; startup creates `MEILISEARCH_INDEX` (default `documents`, primary key
`id`) when missing. `bootstrap/search.go` builds the client and
`src/shared/search.go` exposes `EnsureIndex`, `IndexDocument`,
`DeleteDocument` and the generic `shared.Search[T](ctx, client, query, limit)`.
Leave the variables unset to keep the feature off.

### Events

`src/shared/events.go` is a small in-process broadcast bus (`EventBus[E]`) for
notifying subscribers without a broker. `Subscribe()` returns a subscription
with `Events()` and `Close()`.

### Keycloak login and session helpers (optional)

Set `AUTH_ENABLED=true` and `AUTH_DRIVER=keycloak`, then configure
`KEYCLOAK_*` (see `.env.example`). `/auth/login`, `/auth/callback`, `/auth/me`
and `POST /auth/logout` provide the OIDC authorization-code + PKCE flow; login
transactions and opaque sessions live in the file cache under `CACHE_ROOT`.
The landing page shows the sign-in link and signed-in identity.

`src/shared/session.go` gives handlers one place for authorization:
`OptionalSession`, `RequireSession` (404 when auth is disabled, 401 when
anonymous), `RequireRole` (403 when the role is missing), `AuthContextFor`
(page chrome as `NavAuth`) and `RequireAdminPage` (login redirect for anonymous
visitors, 403 for non-admins, 404 when auth is disabled). Existing page and
health routes stay public: protect application routes explicitly.

## Tests

```bash
docker run --rm -v "$(cygpath -m "$PWD")":/app -w /app lds/go-dev:1.26 go test ./...
```

## Make your own

Copy into `D:\projects\Golang\my-web`, set `APP_HOST`, `docker compose up -d`.

## Backing services

`mysql:3306`, `postgres:5432`, `redis:6379`, `kafka-broker:9092`,
`meilisearch:7700` on `lds-network`.

## Production image

```bash
docker build --target prod -t my-web:prod .
```
