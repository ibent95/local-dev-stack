# 19 · Using the stack from your own project

Everything in LDS is a service on the shared Docker network `lds-network`. A
project consumes it by **joining that network** and **calling the service by
name** — there is nothing to register, no SDK to install and no per-project
proxy config.

> Each service has its own page under **Services** in the sidebar (profile
> toggle, image, URL, in-network address, credentials, snippets). This chapter
> is the general model plus the recipes that are easy to get wrong.

## 1. Two addresses for every service

Every service answers on **two different addresses**, and mixing them up is the
single most common mistake:

| Where your code runs | Use | Example |
| --- | --- | --- |
| Your machine (browser, `curl`, DBeaver, an IDE, a script outside Docker) | published host port, or the `*.test` name | `localhost:4401`, `auth.test` |
| A container on `lds-network` (your app, a worker, a cron job) | **service name + internal port** | `postgres:5432`, `keycloak:8080` |

The host port (`4401`) and the internal port (`5432`) are usually **different
numbers** — [`12 · Ports`](12-ports.md) lists both columns. `localhost` inside a
container means the container itself, never the stack.

The full per-service table is in the **Services** section; e.g.
[PostgreSQL](services/databases/postgres.md).

## 2. Wiring a project in

A project is a normal `docker-compose.yml` next to its code. Two lines matter:

```yaml
services:
  app:
    build: .
    environment:
      # the browser-facing name — the proxy picks the container up automatically
      VIRTUAL_HOST: ${APP_HOST:-myapp.test}
      VIRTUAL_PORT: "3000"
      # every stack service is reachable by name from here
      DATABASE_URL: postgres://app:app@postgres:5432/app
      REDIS_URL: redis://redis:6379/0
      MEILI_URL: http://meilisearch:7700
    networks: [lds-network]

networks:
  lds-network:
    external: true
```

- `external: true` joins the network LDS already created. If you get
  *network lds-network declared as external, but could not be found*, LDS has
  never run: `./lds.sh up proxy`.
- `VIRTUAL_HOST` is enough for `http://myapp.test`; the `proxy` service
  auto-discovers containers, so no nginx edit and no LDS restart.
- `ports:` is **not** needed for containers talking to each other. Publish a
  port only when you want to hit the app from the host directly.
- The `lds` command and the services must be running: `./lds.sh up proxy
  postgres redis` (or flip the matching `LDS_ENABLE_*` toggles and run
  `./lds.sh up`).

Template projects already do all of this — `./lds.sh new node myapi` gives you a
working compose file (see [`07 · Create a project`](07-create-new-project.md)).

### `*.test` names from the host

Either point your adapter/DNS at `127.0.0.1` once (`./lds.sh init`), or run
`./lds.sh hosts-sync` after adding a project — the hosts file has no wildcard,
so new names need a re-sync.

## 3. Where the credentials are

All values live in `.env` at the repo root and are injected by compose — never
hard-code them in a project. The ones you will actually paste into an app:

| Variable | Used by |
| --- | --- |
| `MYSQL_*`, `MARIADB_*`, `POSTGRES_*`, `MSSQL_*`, `ORACLE_*` | the SQL databases |
| `MONGO_*` | Mongo (root + app users) |
| `MEILISEARCH_MASTER_KEY` | Meilisearch |
| `KEYCLOAK_ADMIN_PASSWORD`, `KEYCLOAK_API_CLIENT_SECRET` | Keycloak |
| `RUSTFS_ACCESS_KEY` / `RUSTFS_SECRET_KEY` | S3-compatible object storage |
| `KAFKA_*`, `RABBITMQ_*` | brokers |

Print one without opening the file: `grep '^POSTGRES_' .env`. Each service page
lists the variables it reads.

## 4. Recipes

### SQL database (MySQL · MariaDB · Postgres · SQL Server · Oracle)

Use the internal port and the `app` database/user that `up` provisions
(`mysql-init` / `POSTGRES_INIT_SPECS` create it):

```bash
# from a container
mysql://app:app@mysql:3306/app
postgres://app:app@postgres:5432/app
# from the host
mysql -h 127.0.0.1 -P 4400 -u app -p app
psql -h 127.0.0.1 -p 4401 -U app app
```

Create an extra database for your app in `configs/postgres/init/` (runs on the
first boot of an empty volume) or just `CREATE DATABASE` once. Details:
[MySQL](services/databases/mysql.md) · [Postgres](services/databases/postgres.md)
· [MSSQL](services/databases/mssql.md) · [Oracle](services/databases/oracle.md).

### Redis · Valkey · Memcached

```bash
REDIS_URL=redis://redis:6379/0          # no auth: no password is set on the stack
VALKEY_URL=redis://valkey:6379/0
MEMCACHED_SERVERS=memcached:11211
MONGO_URL=mongodb://app:app@mongo:27017/app?authSource=app
```

The root Mongo user lives in `admin` (`MONGO_ROOT_USERNAME` /
`MONGO_ROOT_PASSWORD`), the app user in the app database (`MONGO_USER` /
`MONGO_PASSWORD`).

Caches are **not** persisted for app data — use a database for anything you
cannot rebuild. See [Redis](services/databases/redis.md).

### Kafka

Two listeners on purpose: `kafka-broker:9092` for clients **inside**
`lds-network`, `localhost:4420` for clients on the host. From a container:

```bash
KAFKA_BROKERS=kafka-broker:9092
```

Connect workers (`connect-debezium:8083`, `connect-generic:8083`) and the
Apicurio schema registry (`schema-registry:8080`) are on the same network. Full
walkthrough: [`09 · Kafka + Debezium`](09-kafka-debezium.md).

### RabbitMQ

```bash
AMQP_URL=amqp://app:app@rabbitmq:5672/
# management UI from the host: http://localhost:4411
```

### Cassandra

CQL only, internal `9042` (`cassandra:9042`); internode ports stay closed. The
upstream image has no authenticator, so any username/password pair is accepted.
See [Cassandra](services/databases/cassandra.md).

### Meilisearch

```bash
MEILI_URL=http://meilisearch:7700
MEILI_MASTER_KEY=<MEILISEARCH_MASTER_KEY from .env>
```

Authentication is off by default in dev: the admin dashboard at `meili.test`
opens without a login and requests need no key. If you enable
`MEILI_MASTER_KEY` in compose, every request needs
`Authorization: Bearer <master key>` (without it the API answers `401`).
Create an index once, then write documents:

```bash
K=$MEILISEARCH_MASTER_KEY
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '[{"id":1,"name":"Keyboard"}]' http://localhost:4545/indexes/products/documents
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"q":"keybord"}' http://localhost:4545/indexes/products/search
```

Page: [Meilisearch](services/observability/meilisearch.md).

### Keycloak (OIDC / OAuth2 login)

One issuer for every project. The realm `lds` already ships the clients
`lds-web` (public SPA, PKCE) and `lds-api` (confidential + secret) and the roles
`admin` / `developer` / `viewer`; users come from LLDAP.

```bash
# browser side — must be the pinned public origin
OIDC_ISSUER=http://auth.test/realms/lds
OIDC_CLIENT_ID=lds-web
OIDC_REDIRECT_URI=http://myapp.test/auth/callback
# server side (JWKS, introspection, admin API) — internal name is fine
OIDC_ISSUER_INTERNAL=http://keycloak:8080/realms/lds
OIDC_CLIENT_SECRET=<KEYCLOAK_API_CLIENT_SECRET>   # only for lds-api
```

Rules that save an afternoon:

- **Validate `iss` against the public origin.** Tokens are minted with
  `KEYCLOAK_PUBLIC_URL`, so compare the claim with `http://auth.test/realms/lds`
  (or `https://…` with TLS on) even when you fetched the JWKS through
  `keycloak:8080`.
- **Open the admin console at the pinned origin** (`auth.test`), not
  `localhost:4546`, or the third-party-cookie iframe check fails.
- **New redirect URIs** go on the `lds-web` client in the admin console; with
  HTTPS on, add the `https://` variant too.

Page: [Keycloak](services/identity/keycloak.md).

### S3-compatible storage (RustFS)

```bash
AWS_ENDPOINT_URL=http://rustfs:9000
AWS_ACCESS_KEY_ID=<RUSTFS_ACCESS_KEY>
AWS_SECRET_ACCESS_KEY=<RUSTFS_SECRET_KEY>
AWS_REGION=us-east-1
AWS_S3_FORCE_PATH_STYLE=true        # most SDKs need path-style on a local endpoint
```

### Email (Mailpit)

The `mail` profile is a catch-all SMTP server with a web inbox — nothing leaves
the machine.

```bash
MAIL_HOST=mailpit
MAIL_PORT=1025
MAIL_FROM=dev@lds.test
# inbox: http://localhost:4513 (or mailpit.test)
```

### Grafana: metrics, logs and traces

Three independent channels. Two need no work at all:

| Channel | What you do | Where it shows up |
| --- | --- | --- |
| **Logs** | nothing — log to stdout/stderr | Alloy tails every container into Loki: `{container="myapp"}` |
| **Metrics (pull)** | expose `/metrics`, add a job in `configs/prometheus/prometheus.yml` | Grafana → Explore → Prometheus |
| **Traces / push metrics** | set `OTEL_EXPORTER_OTLP_ENDPOINT` | Tempo (traces), Loki, Prometheus remote-write |

```yaml
# configs/prometheus/prometheus.yml — inside scrape_configs
  - job_name: myapp
    static_configs:
      - targets: ["myapp:3000"]      # container name + internal port
```

Then `./lds.sh restart monitoring` (the file is bind-mounted; Prometheus reloads
on restart). A target that is down simply shows as DOWN under Status → Targets.

```bash
# in the app container (or http://localhost:4318 from the host)
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4318
OTEL_SERVICE_NAME=myapp
```

Even with zero instrumentation, cAdvisor already reports CPU/memory/network
**per container**, so "which container is eating RAM" works out of the box.
Page: [Monitoring](services/observability/monitoring.md).

### Browsing a service from the desktop

- **DBX** (`db.test` / `:4501`) for SQL/NoSQL/CQL/LDAP/Kafka — the stack
  connections are pre-seeded.
- **phpCacheAdmin** (`cache.test` / `:4500`) for Redis, Valkey and Memcached.

## 5. When it does not connect

| Symptom | Cause | Fix |
| --- | --- | --- |
| `lookup postgres on 127.0.0.11: no such host` | your container is not on `lds-network` | add `networks: [lds-network]` + `external: true` |
| `connection refused` to `localhost:PORT` from a container | `localhost` is the container itself | use the service name and the internal port |
| `network lds-network … could not be found` | LDS never started | `./lds.sh up proxy` |
| `*.test` does not resolve | no wildcard DNS / hosts entry | `./lds.sh init` or `./lds.sh hosts-sync` |
| `404` from the proxy for `myapp.test` | container not running, or no `VIRTUAL_HOST`/`VIRTUAL_PORT` | check `docker ps` and the env |
| `401` from Meilisearch | `MEILI_MASTER_KEY` is enabled and the key is missing/wrong | send `Authorization: Bearer $MEILISEARCH_MASTER_KEY` (or keep auth off) |
| Keycloak: *Timeout when waiting for 3rd party check iframe* | console opened on the wrong origin | use `KEYCLOAK_PUBLIC_URL` (`auth.test`) |
| `unauthorized` on Redis/Valkey | an `AUTH` was sent but the stack sets no password | drop the password from the URL/`AUTH` |

Quick probes:

```bash
docker run --rm --network lds-network curlimages/curl -s http://postgres:5432   # expect a reset, not "no such host"
docker compose exec app getent hosts postgres
curl -s http://localhost:4545/health        # Meilisearch
curl -s http://localhost:4533/-/ready       # Prometheus is on 4533
```

## 6. A service that is not in the stack yet

Do not hand-roll a container inside your project — add it as a **profile** so
every project (and the dashboard, hosts-sync and docs) sees it. The checklist:

1. `docker-compose.yml`: service with `profiles: ["<name>"]`, an image (DHI when
   one exists), `${VAR:-default}` env, a **named volume**, a **healthcheck**,
   `mem_limit`, a host port in the free `44xx`/`45xx` range, `lds-network`.
2. `.env` + `.env.example`: `LDS_ENABLE_<NAME>=false` and its variable block.
3. `scripts/run/up.sh` **and** `up.bat`: add `<name>` to the canonical list.
4. `configs/web/dashboard/index.php`: an entry in the right group, with its
   internal port (the dashboard pings it).
5. `docs/{en,id}`: a page under `services/<group>/`, plus `01-overview`,
   `12-ports`, `13-profiles` (toggle table), `18-credits` (licence + version),
   and `CLAUDE.md`.
6. Optional, for a database: `configs/dbx/connections.<name>.seed.json` and an
   entry in `scripts/run/dbx-seed.sh` / `.bat`.
7. Verify: `docker compose --profile <name> config`, then `./lds.sh up <name>`,
   wait for **healthy**, and do one real round-trip.

The `cassandra` profile was added exactly this way and is a good diff to copy.

---

Next: browse the **Services** section for the page of each profile, or read
[`12 · Ports`](12-ports.md) for the full host/internal port map.
