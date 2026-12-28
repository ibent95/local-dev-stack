# web-template-rust

Rust **web app** — Actix Web 4 + askama templates + SeaORM 2 / MongoDB,
server-rendered HTML with cargo-watch hot-reload, routed at
`http://web-template-rust.test`.
The API counterpart is `svc-template-rust` (returns JSON).

The demo is intentionally a **baseline**, not a CRUD app: one controller renders
a landing page, one SCSS source compiles to CSS, and a little vanilla JavaScript
adds the theme toggle and character counter. Use this structure as the reference
when building the other templates.

> Why Actix and not Axum? The template's main feature is `framework/build.rs`,
> which discovers `#[get]`/`#[post]`/`#[route]` attributes in `src/controllers`
> and regenerates the route table on every build. That is Actix-specific; an
> Axum version would declare routes in one `Router` and lose the codegen.

## What's included

- `src/controllers/home_controller.rs` — `GET /` renders the landing page;
  `POST /greet` redirects back with the result (Post/Redirect/Get).
- `src/requests/greet_request.rs` — accepted form/query fields and server-side
  validation; the form rejects unknown fields.
- `src/responses/greet_response.rs` — the explicit values exposed to the page.
- `src/models/user_model.rs` — an unused example SQL User entity; no users
  table or user route is created by the starter.
- `src/{services,repositories,models}/example_*` — a separate, connected
  service → repository → model example for SQL and MongoDB, not called by the
  landing page.
- `src/controllers/health_controller.rs` - `GET /health`, 200 only while the
  database answers.
- `src/controllers/metrics_controller.rs` - `GET /metrics`, Prometheus text
  counters for handled and in-flight HTTP requests.
- `src/middlewares/rate_limit.rs` - in-memory fixed-window write throttle
  (`POST`/`PUT`/`PATCH`/`DELETE`) with optional trusted proxy hops;
  `metrics_middleware.rs` records the request counters.
- `templates/index.html` - askama template, compiled into the binary and
  auto-escaped.
- `static/scss/style.scss` — SCSS source: variables, mixins, nesting and a
  light/dark token set.
- `static/css/style.css` — compiled from the SCSS by `framework/build.rs` and
  served from `/static` by `actix-files`.
- `static/js/app.js` — plain JavaScript: persisted theme toggle and live
  character counter.
- `static/favicon.svg` — example static asset outside CSS/JS.
- `config/` — declarative settings: one module per service, each reading and
  validating its own environment variables.
- `bootstrap/` — the factories `serve.rs` calls to build the database, cache,
  Redis, storage, auth, Keycloak, LDAP and optional Meilisearch services, plus
  the route table.
- `src/shared/` - reusable cache, logging, metrics, Redis, Keycloak, LDAP,
  events, Meilisearch search, session helpers (including page auth) and
  local/S3 storage services.
- `src/commands/migrate.rs` + `migrations/` - `cargo run -- migrate` applies SQL
  migrations through SQLx (SQLite, PostgreSQL, MySQL/MariaDB).
- `framework/build.rs` — regenerates `src/*/mod.rs`, `src/commands/mod.rs`, the
  route registrations in `bootstrap/routes.rs`, and compiles the SCSS.

## Run

```bash
../../scripts/run/up.sh proxy     # once
docker compose up -d              # http://web-template-rust.test
```

First start compiles dependencies (slow; the SCSS compiler adds a little to the
first build). The cache volumes speed up later rebuilds. Edit `src/`, `config/`,
`bootstrap/`, `framework/`, `templates/` or `static/scss/` — cargo-watch reruns (it polls, so
this also works on Docker Desktop bind mounts). JavaScript and the generated CSS
are served from disk, so a browser refresh is enough for those.

## Frontend

`static/scss/style.scss` is the only style source. `framework/build.rs` uses the
pure-Rust `grass` crate to compile it into `static/css/style.css` on every build,
so no Node or Sass binary is required. The compiled CSS is committed so the
template is usable on a fresh checkout and the result is easy to inspect.

`static/js/app.js` is plain ES2020, loaded with `defer`. It stores the chosen
theme in `localStorage`, updates the toggle label, and keeps the character
counter in sync. A tiny inline script in `index.html` applies the saved theme
before first paint to avoid a flash.

The page uses CSS custom properties for light/dark tokens. A saved theme wins;
otherwise `prefers-color-scheme` decides.

## Routes

| Method | Path          | Purpose                                      |
| ------ | ------------- | -------------------------------------------- |
| `GET`  | `/`           | Controller-rendered landing page             |
| `POST` | `/greet`      | Validate the form, then `303` to `/?name=…`  |
| `GET`  | `/health`     | Readiness probe (pings the database)         |
| `GET`  | `/metrics`    | Prometheus text counters (HTTP requests)     |
| `GET`  | `/static/...` | CSS, JavaScript and other public assets      |

`GET /greet` answers `405 Method Not Allowed`: the form intentionally uses
`POST`, so the method semantics are visible in the network panel.
When the Keycloak driver is enabled, `/auth/login`, `/auth/callback`, `/auth/me`
and `POST /auth/logout` provide the optional login flow.

## CLI

`cargo run` serves. The other subcommands run through the same binary:

```bash
cargo run -- watch                       # host-side cargo-watch
cargo run -- make controller reports     # ReportsPage + templates/reports.html
cargo run -- make service reports        # src/services/reports_service.rs
cargo run -- make repository reports     # src/repositories/reports_repository.rs
cargo run -- make model reports          # src/models/reports_model.rs
cargo run -- make request reports        # src/requests/reports_request.rs
cargo run -- make response reports       # src/responses/reports_response.rs
cargo run -- make middleware auth        # src/middlewares/auth_middleware.rs
cargo run -- make enum status            # src/enums/status_enum.rs
cargo run -- make module billing         # complete connected module + page
```

Run these commands from the project root (or `docker compose exec rust cargo
run -- make module billing` in the dev container). They require the source
tree and stubs, which are not included in the production image. Names start
with a lowercase letter and use lowercase letters, digits, `_` or `-`;
hyphens become underscores and `self` is reserved. Existing files are never
overwritten: the command fails before generating anything if any target already
exists. In particular, the bundled `user_model.rs` prevents `make module user`
from replacing it.

`make module billing` creates a controller, service, repository, model, request,
response and HTML page. `GET /billing` renders the page without querying a
table. `GET /billing/{id}` validates a positive ID, then calls the service →
repository → model and maps only `id` and `name` into the JSON response.
`internal_code` stays in the model and is not returned. Missing records return
404; non-positive IDs return 400.

The generated entity expects a `billing` SQL table or MongoDB collection;
neither the generator nor the app creates example data. Add a SQL migration
before using the data route. For example, the SQLite schema and sample row are:

```sql
CREATE TABLE billing (id INTEGER PRIMARY KEY, name TEXT NOT NULL, internal_code TEXT);
INSERT INTO billing (id, name, internal_code) VALUES (1, 'Example', 'private');
```

For MongoDB the generated model uses an integer `_id`, not MongoDB's default
`ObjectId`. A corresponding document is:

```javascript
db.billing.insertOne({ _id: NumberLong(1), name: "Example", internal_code: "private" })
```

`GET /billing/1` then returns `{"id":1,"name":"Example"}`. Customize the
fields, ID type, validation, mapping and migration for your application. The
same generated repository dispatches to the selected driver. Individual
`make service` and `make repository` commands produce independent skeletons;
wire them yourself or use `make module` for the connected example.

Add a routed function to any controller and `framework/build.rs` registers it
on the next build — there is no route table to edit.

For the bundled unit tests in the dev image, use `cargo test --lib --bins`.
The image does not include `rustdoc`, which bare `cargo test` also requires.
The ignored Redis, PostgreSQL and MongoDB integration tests write cache data;
run them only against isolated test servers. Their `LDS_TEST_REDIS_URL`,
`LDS_TEST_POSTGRES_URL` or `DB_DRIVER=mongodb` / `DB_*` settings must point
to those test servers, not an application's existing database.
The ignored LDAP integration test also requires an isolated test directory:
set `LDS_TEST_LDAP_URL`, `LDS_TEST_LDAP_BASE`, `LDS_TEST_LDAP_BIND_DN` and
`LDS_TEST_LDAP_BIND_PASSWORD` for its synthetic account.
The ignored `live_keycloak_discovery` test reads only provider metadata and
public keys. Set `LDS_TEST_KEYCLOAK_ISSUER` and
`LDS_TEST_KEYCLOAK_INTERNAL_ISSUER`, then run
`cargo test --lib live_keycloak_discovery -- --ignored`.

## Layout

```
config/            declarative settings - env vars read and validated here
  app.rs           APP_ENV / APP_DEBUG, BIND_ADDR, PORT, HOSTNAME
  database.rs      DB_*: driver, connection URL, SQLite file
  cache.rs         CACHE_*: cache driver
  redis.rs         REDIS_*: optional Redis URL
  storage.rs       STORAGE_* / AWS_*: local or S3-compatible backend
  auth.rs          AUTH_*: authentication driver
  keycloak.rs      KEYCLOAK_*: OIDC client config
  ldap.rs          LDAP_*: directory parameters
  search.rs        MEILISEARCH_*: optional full-text search
  rate_limit.rs    RATE_LIMIT_*: write-request throttle
  mod.rs           shared env readers and validators
bootstrap/         factories called by src/commands/serve.rs
  database.rs      selected SQL or MongoDB connection
  cache.rs         cache backend and namespace
  redis.rs         optional Redis connection
  storage.rs       local or S3-compatible storage
  auth.rs          optional auth-framework initialization
  keycloak.rs      Keycloak provider discovery
  ldap.rs          optional LDAP connection probe
  search.rs        optional Meilisearch client + index setup
  routes.rs        static files + generated controller registrations
framework/          binary, codegen and make stubs
  build.rs          generates mod.rs / commands / routes, compiles SCSS
  main.rs           clap entrypoint -> commands/serve
migrations/         SQL files applied by `cargo run -- migrate`
src/
  commands/         serve, watch, make, migrate
  controllers/      HTTP handlers (actix attributes), health + metrics
  middlewares/      rate_limit.rs + metrics_middleware.rs
  services/         business rules + example service
  repositories/     database access + example repository
  models/           SQL/MongoDB examples and an unused SQL User entity
  requests/         input fields and validation
  responses/        explicit output fields / view models
  shared/           database, cache, logging, metrics, Redis, Keycloak, LDAP,
                    events, Meilisearch search, session/auth helpers and
                    storage services, plus the utility() accessor (response,
                    log, UUID, HTTP)
  error.rs          AppError -> HTTP status
  state.rs          AppState (db, cache, Redis, storage, optional auth/Keycloak/LDAP/search,
                    hostname, APP_ENV, APP_DEBUG)
templates/          askama templates (compiled into the binary)
static/
  scss/style.scss   style source
  css/style.css     generated stylesheet (served from /static)
  js/app.js         browser behaviour
  favicon.svg       example static asset
  images/           pictures referenced as /static/images/<file>
```

## Environment

`APP_ENV` selects the environment a process runs in; `APP_DEBUG` how much of
an error may be shown. Both are read once at startup, after `.env` is loaded,
and reach the rest of the app through `AppState` and `config::app`.

| Value         | Meaning                                                     |
| ------------- | ----------------------------------------------------------- |
| `develop`     | local development: verbose logging, debug detail allowed     |
| `staging`     | pre-production rehearsal: production behaviour, own settings  |
| `production`  | the safe default when `APP_ENV` is unset                     |

Aliases are accepted — `dev`, `development` and `local` → `develop`,
`stage` → `staging`, `prod` → `production`. Anything else stops startup with
a message that names `APP_ENV`, the way an unknown `DB_DRIVER` does.

| Behaviour                   | `develop`             | `staging` | `production` |
| --------------------------- | --------------------- | --------- | ------------ |
| default `RUST_LOG` filter   | `debug,actix_web=info`| `info`    | `info`       |
| `APP_DEBUG` default         | `true`                | `false`   | `false`      |
| value when `APP_ENV` unset  | —                     | —         | ✅ fails safe |

A non-empty `RUST_LOG` always wins over the environment's default filter, so
`RUST_LOG=trace cargo run --` still works everywhere; the same goes for an
explicit `APP_DEBUG=true|false`, which overrides the derived default in either
direction. The startup line records the decision:

```text
web server listening on 0.0.0.0:3000 (APP_ENV=develop, debug=true)
```

`config/app.rs` is the only module that reads these variables; it exposes
`environment()`, `debug()`, `default_log_filter()`, `bind()` and `hostname()`.
The dev Compose service sets `APP_ENV=develop`, the `prod` image bakes
`APP_ENV=production` (override with `docker run -e APP_ENV=staging`), and
`framework/main.rs` derives the log filter from it before the logger starts.

## Rate limiting and metrics

Every `POST`, `PUT`, `PATCH` and `DELETE` request passes the in-memory
fixed-window limiter (`src/middlewares/rate_limit.rs`); other methods pass
through. Exceeding the limit returns `429 Too Many Requests` before the
handler runs. Limits are counted per client IP:

| Variable                    | Default | Meaning                                                   |
| --------------------------- | ------- | --------------------------------------------------------- |
| `RATE_LIMIT_REQUESTS`       | `60`    | Writes allowed per IP per window (at least 1)             |
| `RATE_LIMIT_WINDOW_SECONDS` | `60`    | Fixed window length in seconds (at least 1)               |
| `RATE_LIMIT_TRUSTED_HOPS`   | `0`     | Reverse proxies trusted to append `X-Forwarded-For`       |

With `RATE_LIMIT_TRUSTED_HOPS=0` the header is ignored and the socket address
is used (safe when the process is exposed directly). The Compose service and
`.env.example` set `1` because the LDS nginx proxy sits in front of the app
and appends the real client IP. Trusted entries are read from the right of the
chain; entries further left are client-supplied and ignored. The limiter
remembers at most 10,000 keys, pruning expired windows when full, and lives in
this process only - use a shared store such as Redis when running several
instances. Invalid values stop startup like other configuration errors.

`GET /metrics` (`src/controllers/metrics_controller.rs`) returns Prometheus
text exposition format (0.0.4):

- `app_http_requests_total{method="GET",status="200"}` - handled requests,
  counted by the outermost `metrics_middleware` (so 404, 405, 429 and 500
  responses are included).
- `app_http_in_flight` - requests currently being handled.

The counters are plain atomics and a small map in `src/shared/metrics.rs` (no
extra crate). Add application counters there and emit their HELP/TYPE/samples
from `render()`. The endpoint is public like `/health`; restrict it at the
proxy if metrics must stay private, or scrape
`http://<service>:3000/metrics` from Prometheus on `lds-network`.

## Meilisearch (optional)

Set `MEILISEARCH_URL` and `MEILISEARCH_MASTER_KEY` together to enable full-text
search; startup creates `MEILISEARCH_INDEX` (default `documents`, primary key
`id`) when missing. `bootstrap/search.rs` builds the client and
`src/shared/search.rs` exposes `ensure_index`, `index_document`,
`delete_document` and `search` (typed hits). Use the LDS `meilisearch` profile
(`http://meilisearch:7700` on `lds-network`). Leave the variables unset to keep
the feature off; the client is available as `state.search`.

## Events

`src/shared/events.rs` is a small in-process broadcast bus (`EventBus<E>`) for
notifying subscribers without a broker. Register it in `AppState` or as
`web::Data` when you need application events.

## Database

SeaORM handles [SQLite, PostgreSQL and MySQL/MariaDB](https://www.sea-ql.org/SeaORM/docs/install-and-config/database-and-async-runtime/);
the [official MongoDB driver](https://docs.rs/mongodb/latest/mongodb/) handles
MongoDB. At startup the application connects to one selected
database, and `/health` pings it. The baseline page does not use a table or
collection. Add SQL files under `migrations/` (`<version>_<name>.sql`) and run
`cargo run -- migrate` (or `docker compose exec app cargo run -- migrate`) to
apply them through SQLx; the unused example repository expects an `examples`
table or collection. No example or user data is created automatically.

Configure the connection using `DB_DRIVER` and the `DB_*` fields in
`.env`. SQLite is the default when no database configuration is set. To select
PostgreSQL, for example:

```dotenv
DB_DRIVER=postgres
DB_HOST=postgres
DB_PORT=5432
DB_DATABASE=app
DB_USERNAME=app
DB_PASSWORD=your-local-database-password
```

`DB_DRIVER` accepts `sqlite`, `postgres`/`postgresql`, `mysql`, `mariadb`,
or `mongodb`/`mongo`. PostgreSQL defaults to `postgres:5432`, MySQL to
`mysql:3306`, MariaDB to `mariadb:3306`; the default SQL database and username
are `app`, and no password is assumed. The hostnames and ports are for containers on
`lds-network`, not host-published ports. SQLite uses `DB_DATABASE` as a file
path (default `data/app.db`) or `:memory:` and ignores the network settings.
Parent directories for a new SQLite file are created automatically.

For the LDS MongoDB profile, use its existing app user and database:

```dotenv
DB_DRIVER=mongodb
DB_HOST=mongo
DB_PORT=27017
DB_DATABASE=app
DB_USERNAME=app
DB_PASSWORD=your-local-mongodb-password
DB_REPLICA_SET=rs0
```

MongoDB defaults to `mongo:27017` and database `app`. Supply both credentials
or neither. `DB_AUTH_DATABASE` defaults to `DB_DATABASE`; set it to `admin`
for a root user. `DB_REPLICA_SET` is optional, `DB_TLS=true` enables
certificate-verified TLS, and `DB_DIRECT_CONNECTION=true` can help when a
Docker replica set exposes only one endpoint to a host-run app. These options
apply only to MongoDB. The simple configuration accepts one seed host; the
driver can discover the other replica-set members. Advanced TLS and topology
settings can be added in `config/database.rs`.

Username and password settings are escaped by the app. Keep credentials in
`.env`, not source control. For passwords containing `$`, use a single-quoted
value in `.env` to prevent Compose interpolation. Advanced SQL driver options
such as TLS modes require customizing `config/database.rs`.

**Migration:** rename an existing `DB_CONNECTION` key to `DB_DRIVER`, keeping
its value and the other `DB_*` settings. A legacy `DB_CONNECTION` without
`DB_DRIVER`, or one that disagrees with it, stops startup rather than silently
switching databases. `DATABASE_URL` is not used for connections; if it is the
only old database setting, startup likewise requires the new `DB_*` settings.

After changing `.env`, recreate the Compose service so Docker passes the new
environment: `docker compose up -d --force-recreate rust`. Ensure the selected
database/profile is running and the database and user already exist.

Repositories can match on `AppDatabase::Sql` or `AppDatabase::Mongo` to use
the corresponding driver's API. If removing database support entirely,
remove both drivers and the database startup/state/health code; also choose
`file` or `redis` rather than the database cache.

## Shared services

The initialized services are available from `web::Data<AppState>` in a
controller and can be passed to a service/repository. Errors propagate through
`AppError`, which maps `BadRequest`, `Unauthorized`, `Forbidden`, `NotFound`
and `ServiceUnavailable` to their statuses and has an `Internal` variant for
unexpected failures; internal and dependency details are logged, never
returned in an HTTP 500 body.

### Logging

`src/shared/logging.rs` initializes `env_logger` and re-exports `debug!`,
`info!`, `warn!`, `error!` and `trace!`. Set `RUST_LOG=info` or a per-module
filter in `.env`. Actix request logging uses the same logger.

```rust
use crate::shared::logging::info;
info!("report generated");
```

### Cache

`CACHE_DRIVER=file` (default), `database`, or `redis` selects a shared cache
available as `state.cache`. `CACHE_PREFIX` isolates applications sharing a
backend and defaults to the package name. Keys are hashed before storage.
Values are bytes; `get` returns `None` for missing or expired entries, `set`
accepts an optional TTL, and `delete` is idempotent. A TTL must be at least
one millisecond; `None` keeps the value until it is overwritten or deleted.
Backend errors are returned instead of silently falling back.

```rust
use std::time::Duration;

// state: &AppState, in an async function returning Result<_, AppError>
state.cache.set("profile:42", b"cached", Some(Duration::from_secs(60))).await?;
let value = state.cache.get("profile:42").await?; // Option<Vec<u8>>
state.cache.delete("profile:42").await?;
```

- **file:** `CACHE_ROOT` defaults to `data/cache`; keep this directory
  writable and protected from untrusted symlinks. Operations use an advisory
  file lock and atomic replacement. The filesystem must support file locking
  when multiple processes share it.
- **database:** uses the database selected by `DB_DRIVER`. At startup it
  creates the reserved `lds_cache_entries` table or MongoDB collection and
  requires permission to create it; MongoDB also creates a TTL index.
- **redis:** uses the `REDIS_*` connection below and connects even when
  `REDIS_ENABLED=false`. Redis applies the TTL atomically with
  [`SET ... PX`](https://redis.io/docs/latest/commands/set/).

Expired file and SQL entries are removed when read; entries never read again
remain until overwritten or removed by your maintenance process.
[MongoDB TTL cleanup is asynchronous](https://www.mongodb.com/docs/manual/core/index-ttl/),
so the cache also checks expiration on every read.
Changing `CACHE_PREFIX` leaves the old namespace untouched. `/health` checks
the primary database, not the cache.

### Redis

Redis is **separate** from the primary database and disabled by default unless
`CACHE_DRIVER=redis`. For direct Redis access set `REDIS_ENABLED=true`, then
set `REDIS_HOST`, `REDIS_PORT`, `REDIS_DATABASE`,
and optional `REDIS_USERNAME`/`REDIS_PASSWORD`. The defaults are
`redis:6379`, database `0`, with no credentials; a username requires a password.
Alternatively set `REDIS_URL`
(`redis://` or `rediss://`); when set, it overrides the separate Redis fields.
`rediss://` verifies certificates against the system trust store. Use
URL-encoded credentials in a URL. An enabled Redis connection is checked
at startup; connection failures stop startup. The connection manager reconnects
after a dropped connection, while reporting failed commands to the caller.
`/health` checks the primary database only, not Redis.

```rust
// state: &AppState, in an async function returning Result<_, AppError>
if let Some(cache) = &state.redis {
    cache.set("example:greeting", b"hello").await?;
    let value = cache.get("example:greeting").await?; // Option<Vec<u8>>
    cache.delete("example:greeting").await?;
    // Handle a missing value as appropriate for the application.
}
```

`set` has no expiry. For TTLs or other Redis commands, use the cloned manager
from `cache.connection()` with `redis::AsyncCommands`.

### Local and S3 storage

`STORAGE_DRIVER=local` stores objects under `STORAGE_ROOT` (default
`data/storage`, relative to the app working directory). That default directory
is ignored by Git; mount a persistent volume in production and protect the
directory from untrusted symlinks. `put` overwrites an existing object, `get`
returns bytes or an error, and `delete` succeeds if the object is already absent.
Keys are relative object names such as `reports/example.txt`; absolute paths,
empty segments, `.`/`..`, backslashes, colons and control characters are rejected.

```rust
// state: &AppState, in an async function returning Result<_, AppError>
state.storage.put("reports/example.txt", b"hello".to_vec()).await?;
let bytes = state.storage.get("reports/example.txt").await?;
state.storage.delete("reports/example.txt").await?;
```

For S3 or the stack's RustFS, create a bucket first and configure:

```dotenv
STORAGE_DRIVER=s3
AWS_BUCKET=your-bucket
AWS_DEFAULT_REGION=us-east-1
AWS_ENDPOINT_URL=http://rustfs:9000
AWS_ACCESS_KEY_ID=your-access-key
AWS_SECRET_ACCESS_KEY=your-secret-key
# AWS_SESSION_TOKEN=your-session-token
```

For AWS S3, omit `AWS_ENDPOINT_URL` to use the standard endpoint. This starter
requires explicit access and secret keys; it does not load IAM roles or AWS
profile files. Temporary session tokens are supported but must be refreshed
and the service recreated before they expire. Storage initialization validates
configuration but does not contact the bucket; permission/network failures are
reported on the first operation. S3-compatible endpoints use path-style requests.
The bundled image uses Rustls with the `ring` provider for TLS; it provides
standard TLS but not post-quantum hybrid key exchange.

When upgrading an existing project, rename `STORAGE_DISK` to `STORAGE_DRIVER`
without changing its value. Startup rejects the old setting on its own or a
conflict between the two rather than silently switching storage backends.

### Authentication foundation

[`auth-framework`](https://docs.rs/auth-framework/0.6.0-rc348/auth_framework/)
is pinned to **0.6.0-rc348**, a pre-release; assess its stability and security
before upgrading or deploying. Authentication is disabled by default. Select
the existing local driver with `AUTH_ENABLED=true`,
`AUTH_DRIVER=auth-framework`, and set `AUTH_SECRET` to a unique, cryptographically random
secret of at least 32 bytes (for example, generate one with
`openssl rand -base64 32`). Never commit the secret. Startup fails on a missing, weak or
invalid secret instead of substituting a default. Omitting `AUTH_DRIVER` retains
the `auth-framework` default for existing projects.

The initialized framework is available as `state.auth: Option<Arc<AuthFramework>>`;
for example, a service can call `auth.users()`, `auth.tokens()`, or
`auth.authenticate(...)` once it handles the disabled case. This local driver
does not create users, login pages, routes, or Actix authentication middleware.
The unused `User` model is not connected to it. Enabling the library alone
**does not protect any route**.

The configured auth storage and audit log are **in memory**, separate from
`DB_DRIVER`, `CACHE_DRIVER`, and `STORAGE_DRIVER`. Accounts, sessions, tokens
and audit records are lost on restart and not shared across instances; the
upstream library rejects this backend when its production environment is
selected. This is a development foundation, not a production-ready auth
deployment. Configure and review a persistent auth backend, encryption,
credentials, access control, HTTPS and middleware before using it for real
authentication. LDAP is not automatically registered as an auth method.

### Keycloak web login

Set `AUTH_ENABLED=true` and `AUTH_DRIVER=keycloak` to select Keycloak **instead
of** the local auth-framework driver. Use a Keycloak OIDC client with
authorization code flow and PKCE S256, and ensure the callback and
post-logout URLs are allowed. For the LDS realm, `lds-web` is a public PKCE client; a
confidential client can additionally set `KEYCLOAK_CLIENT_SECRET`.

```dotenv
AUTH_ENABLED=true
AUTH_DRIVER=keycloak
KEYCLOAK_ISSUER=http://auth.test/realms/lds
KEYCLOAK_INTERNAL_ISSUER=http://keycloak:8080/realms/lds
KEYCLOAK_CLIENT_ID=lds-web
KEYCLOAK_REDIRECT_URI=http://web-template-rust.test/auth/callback
KEYCLOAK_POST_LOGOUT_REDIRECT_URI=http://web-template-rust.test/
# Required here because the example uses plaintext HTTP.
KEYCLOAK_ALLOW_INSECURE_HTTP=true
```

`KEYCLOAK_ISSUER` must match the public `iss` in Keycloak tokens exactly.
`KEYCLOAK_INTERNAL_ISSUER` is optional and lets the container fetch discovery,
keys, and tokens over `lds-network` without changing that public issuer. HTTP
for either issuer or redirect is rejected unless explicitly allowed above; use
TLS and trusted certificates outside a trusted local network. The callback
must end in `/auth/callback`; the logout redirect must share its origin.
Keycloak must allow both URLs, including their scheme and port. The
example matches the default HTTP LDS setup; use the issuer from your realm's
discovery metadata if `KEYCLOAK_PUBLIC_URL` differs. The bundled `lds-web`
client permits HTTP `*.test` redirects, not HTTPS ones by default. When using
HTTPS, enable it for the stack, trust its certificate, and register the exact
HTTPS callback and logout URLs in your client. Recreate the Compose service
after changing environment settings. Discovery must succeed at startup;
`KEYCLOAK_TIMEOUT_SECONDS` sets the per-request timeout (default 10, range
1–60 seconds).

The page exposes **Sign in with Keycloak**. `/auth/login` redirects to Keycloak,
`/auth/callback` verifies state, PKCE, nonce, issuer, audience and the RS256 ID
token against the current JWKS; `/auth/me` requires a session and returns only
subject, name and realm roles. The CSRF-protected POST `/auth/logout` deletes
the local session and redirects to Keycloak's logout endpoint (Keycloak may ask
for confirmation). Role names are read from `realm_access.roles` in the access
token returned by the token endpoint and cached with the opaque session; the
token itself is not saved. `UserSession::roles` holds the unique role names
(bounded) and `UserSession::has_role("admin")` checks one.
`src/shared/session.rs` provides `optional_session`, `require_session` (404
when auth is disabled, 401 when anonymous) and `require_role` (403 when the
role is missing) so handlers do not read the session cookie themselves. Page
helpers `context()` (page chrome as `AuthContext`/`NavAuth`),
`require_admin_page()` (login redirect for anonymous visitors, 403 for
non-admins, 404 when auth is disabled) live in the same module. The
`profile` handler in `src/controllers/auth_controller.rs` demonstrates mapping
only approved fields to a response. Roles are a starting point, not a complete
authorization model: enforce per-route permissions in the application or
gateway. Existing page and health routes remain public: protect application
routes explicitly before using them for private data.

Login transactions and opaque sessions use `CACHE_DRIVER`; no ID/access
tokens are saved. Protect that cache from untrusted reads and writes, and use
a shared backend for multiple instances. Redis must allow `EVAL` for atomic,
single-use login transactions. `KEYCLOAK_SESSION_TTL_SECONDS`
defaults to 3600 (60–86400); deleting the cache logs users out. Cookies are
HttpOnly and SameSite=Lax, and Secure when the callback uses HTTPS. Local
sessions are not automatically revoked when an administrator ends a Keycloak
session, and their lifetime is independent of the ID token's expiration; keep
their TTL appropriate and add backchannel logout/revocation for
applications that require immediate central logout. Rate-limit login routes at
the edge. Avoid logging callback query strings in the proxy.

### LDAP directory

`LDAP_ENABLED=false` by default, independently of `AUTH_ENABLED`. An enabled
service connects and binds at startup; connection or bind failures stop startup.
Configure a certificate-verified directory, for example:

```dotenv
LDAP_ENABLED=true
LDAP_URL=ldaps://ldap.example.test:636
LDAP_BIND_DN=cn=service,dc=example,dc=test
LDAP_BIND_PASSWORD=your-service-password
LDAP_TIMEOUT_SECONDS=10
```

For STARTTLS, use `LDAP_URL=ldap://host:389` and `LDAP_STARTTLS=true` instead
of `ldaps://`. The connection and TLS handshake use the timeout, and the bind
uses the same timeout. `LDAP_TIMEOUT_SECONDS` accepts 1–3600 seconds. TLS
certificates must be trusted by the container's system CA store; verification
cannot be disabled through these settings. Provide both bind credentials or
neither; with neither, the service binds anonymously.

The LDS `lldap:3890` and `openldap:389` services normally use plain LDAP inside
`lds-network`. To use them for local development only, explicitly set
`LDAP_URL=ldap://lldap:3890` (or `ldap://openldap:389`) and
`LDAP_ALLOW_INSECURE=true`. This sends any bind password without encryption;
never use it on an untrusted network. Both URLs use container ports, not the
host-published ports.

Each `state.ldap` connection is independent, so a bind on one connection
does not change another request's identity. For example, in an async function
returning `Result<_, Box<dyn std::error::Error>>`:

```rust
use ldap3::{ldap_escape, Scope, SearchEntry};

if let Some(directory) = &state.ldap {
    let mut ldap = directory.connect().await?;
    // Escape untrusted input used as a filter value; DN escaping is different.
    let filter = format!("(uid={})", ldap_escape(input));
    let (entries, _) = ldap.with_timeout(directory.timeout())
        .search("ou=people,dc=example,dc=test", Scope::Subtree, &filter, vec!["uid", "cn"])
        .await?.success()?;
    let entries: Vec<_> = entries.into_iter().map(SearchEntry::construct).collect();
    ldap.with_timeout(directory.timeout()).unbind().await?;
    // Process entries without returning unapproved attributes to clients.
}
```

`with_timeout` applies only to the next LDAP operation; use it for each search
or other operation. Drop or unbind the connection when finished. Search limits,
authorization, login flow, and LDAP-to-auth identity mapping are application
responsibilities. Keep LDAP credentials in `.env`, quoting values containing
`$` as described above; recreate the Compose service after changing them.

## Production image

```bash
docker build --target prod -t my-web:prod .
docker run --rm -p 3000:3000 -e PORT=3000 \
  -v "$PWD/data:/app/data" my-web:prod
```

The `prod` stage builds a release binary on `lds/rust-dev` and ships it on
`alpine` with `./static`. `framework/build.rs` compiles the SCSS during the
build, so the image gets the generated CSS; askama templates are already inside
the binary. The SQLite file lives in `/app/data` (mount a volume to keep it).
