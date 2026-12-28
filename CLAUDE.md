# CLAUDE.md — local-dev-stack

Shared local dev infrastructure (Docker Compose) for all projects. Services are
gated behind **profiles** and share one external network `lds-network`.

## Layout

- `docker-compose.yml` — all services, each tagged with a profile.
- `docker-compose.https.yml` — opt-in TLS overlay for the `proxy` service (adds
  the `443` listener + certs mount + `HTTPS_METHOD`). Layered onto the base file
  by `up` only when `LDS_ENABLE_HTTPS=true`; never used alone.
- `.env.example` — copy to `.env`; all config is env-driven with defaults.
- `configs/` — per-service config: `php/` (Dockerfile + ini), `nginx/`
   (mass-vhost), `dns/` (dnsmasq image + conf), `web/dashboard/` (control panel
   `index.php` + `connectors.php`, a Kafka Connect connector builder that proxies
   both workers' REST APIs server-side and renders forms from their config
   schema, + `sonar-report.php`, a printable SonarQube project report (gate ·
   measures · issues; Print/Save-as-PDF or Download HTML), + `docs.php`, the
   in-browser handbook rendered from `docs/` via
   `lib/parsedown.php`),
  `redis/`, `mysql/init/`, `postgres/init/` (SQL run on first boot),
  `mongo/init/` (*.js/*.sh — NOT auto-run: DHI mongodb has no
  docker-entrypoint.sh / initdb.d hook; the RS is set up by `mongo-init`),
  `kafka/` (`controller.properties` + `broker.properties` — the KRaft node
  configs mounted into the DHI kafka image), `kafka/connect/` (Debezium connector
  JSON), `kafka/connect-generic/` (generic Connect: `connect-distributed.properties`
  + `plugins/`),
  `sherlock/` (local web interface for the official Sherlock CLI image),
  `proxy/certs/` (git-ignored dev TLS certs minted by `lds certs`; mounted into
   nginx-proxy only by the HTTPS overlay), `prometheus/` (`prometheus.yml`
   scrape config, bind-mounted), `grafana/provisioning/` (auto-provisioned
   Prometheus datasource), `openvas/` (vendored Greenbone CE companion compose:
   `compose.yaml` + `compose.lds.yml` overlay joining `lds-network`/`lds-dnsnet`),
   and `web/dashboard/tools/` (two static utilities
   served from the control panel: `diff/` rich-text diff + `palette/`
   Coolors-style palette generator).
-  `data/` — bind-mounted user data for tools (git-ignored; each developer has
  their own): `hop/{config,audit,projects}` (Hop pipelines, workflows, connections,
  plus folder-per-project under `projects/`),
  `superset/` (Superset config/cache/projects — metadata lives in the shared
  Postgres `lds_superset`, no longer in this directory),
  `metabase/` (legacy Metabase H2 file — app DB moved to the shared Postgres
  `lds_metabase`; the directory is still mounted as the H2 fallback),
  `dbx/` (DBX connections `dbx.db` + `.dbx/secret.key`; a leftover `dbgate/`
  from the retired DBGate UI may still exist on older checkouts),
  `semgrep/reports/`, `trivy/reports/`, `crg/reports/` (scanner report viewers),
  `sherlock/` (web search jobs and CLI reports),
  `sonarqube/{data,logs,extensions}` + `sonarqube/token` (SonarQube server state +
  cached scanner token; DB in shared Postgres `lds_sonarqube`),
  `openvas/` (Greenbone CE companion state — VT data, psql, gvmd; out-of-stack),
  `playwright/{projects,reports}` (E2E projects + HTML reports),
  `mailpit/` (Mailpit messages), `penpot/assets/` (design assets),
  `instatic/` (SQLite `cms.db` + uploads), `erpnext/{sites,logs}` (Frappe site),
  `snapotter/` (SnapOtter files + AI models), `lldap/` (LLDAP
  SQLite), `openldap/` (OpenLDAP data), `headlessx/` (browser-automation
  source checkout + state).
- `www/` — example PHP project folders (parent dir set by `PHP_PROJECTS_PATH`,
  default `./www`); each `<folder>` is served at
  `<folder>.test`, docroot auto-detected (public/ > htdocs/ > root). Sample in
  `www/example/public/index.php`.
- `lds.sh` / `lds.bat` — single entrypoint dispatching to all scripts
  (`./lds.sh <cmd>`): init, network (status|create|rm|reset), build-bases, up,
  down, rm, start, logs, ps, register-connectors, hosts-sync, build-php. `rm`
  force-removes containers (`compose rm -fs`) per profile; `start` runs one full
  lifecycle (init → down → rm → build-bases if missing → up).
- `base-images/` — shared `lds/*` base images built once, reused by the stack +
  templates. All build **FROM Docker Hardened Images (DHI)** under
  `${DHI_REGISTRY:-dhi.io}` (the dev/`-dev` flavor → ships a shell + apt; DHI
  defaults to a non-root user, so each base does `USER root` for its build +
  runtime steps). `php` → the ONE PHP base `lds/php`: php-fpm + extensions +
  composer + nginx + supervisor + supercronic, bakes the global
  `configs/php-app/*` (default vhost + supervisord), `CMD supervisord`; built
  from the REPO ROOT (to COPY configs). **PHP is the DHI exception:** the
  `dhi.io/php` images are split (a minimal `-dev` build with no php-fpm + no
  `docker-php-ext-*` helpers, and a hardened `-fpm` runtime with no shell/apk),
  so neither can host the fat single container. Instead `lds/php` builds FROM
  `dhi.io/alpine-base:3.24-dev` and installs php-fpm + extensions + nginx +
  supervisor from Alpine's repos (`php` = `php84`). Alpine's curated DHI repo
  carries no php, so the Dockerfile adds the upstream Alpine `main`+`community`
  repos (same shape as debian-base pulling php from Debian). `rdkafka`, `redis`
  and `memcached` ship as apk packages (`php84-pecl-*`, which auto-enable their
  own conf.d ini); `apfd` (no apk package) is compiled via PECL using a throwaway
  `.build-deps` toolchain (gcc/make/phpize) that's `apk del`'d after, so the
  final image ships no compiler. Alpine `apk` has
  no init/postinst machinery, so there's none of the `adm`/`www-data`/
  `invoke-rc.d` daemon-postinst trouble Debian needs worked around. Compat shims
  keep the official-image layout the configs/mounts expect: `php-fpm84` (and
  `php84`/`phpize84`/`php-config84`) symlinked onto `$PATH`, the fpm pool on
  `127.0.0.1:9000` running as the `nginx` user, `/usr/local/etc/php/conf.d`
  symlinked to `/etc/php84/conf.d` (where the compose php service mounts its
  inis), and nginx's `conf.d` symlinked to `http.d` (Alpine includes `server{}`
  blocks from `http.d`, not `conf.d`). supervisord programs are env-toggled: `ENABLE_PHP`,
  `ENABLE_NGINX`, and `ENABLE_CRON` (generic `[program:cron]` = supercronic over
  `/etc/supervisor/crontab`, off by default). Framework templates keep their OWN
  scheduler/queue programs in `/etc/supervisor/conf.d/` (e.g. Laravel's
  `worker.conf`) rather than the generic one.
  The language bases build FROM their DHI per-language `-dev` image (exact
  pinned versions, hardened), all on the **Alpine (musl)** flavor for one OS
  family across the stack: `go-dev` (+air) `FROM dhi.io/golang:1.27-alpine3.24-dev`,
  `rust-dev` (+cargo-watch) `dhi.io/rust:1.99-alpine3.23-dev` (DHI has no Rust
  1.99 Alpine 3.24 tag yet), `node-dev`
  `dhi.io/node:26.3-alpine3.24-dev`, `python-dev` (+watchfiles)
  `dhi.io/python:3.14-alpine3.24-dev`, `java-dev` `dhi.io/eclipse-temurin:25-jdk-alpine3.24-dev`.
  DHI publishes no `maven:*` image, so `java-dev` installs Apache Maven from the
  archive.apache.org binary dist (Alpine's busybox `wget` + gzip-aware `tar`, no
  apk install needed). Note the musl tradeoff: Python wheels / Node native addons
  must have musl builds, else they compile from source. All dev bases also bake in **supercronic**
  (vendored from `assets/`, so their bake context is the repo root), so cron-*
  templates get it from the base locally instead of vendoring per-project.
  Versions are env-driven (`PHP_VERSION`, `GO_VERSION`, … in `.env`; the
  per-language OS/flavor suffix lives in each Dockerfile's `FROM`).
  Build: `./lds.sh build-bases` → `docker
  buildx bake -f docker-bake.hcl` (parallel; `--load` local, `--push` tags to
  `$REGISTRY` as a post-step). The LDS `php`
  service runs `lds/php` (supervisord → php-fpm + nginx, mounts the mass-vhost
  nginx config); every PHP template is `FROM lds/php`.
- `scripts/run/` — `init`, `exec` (run a command / open a shell in a service
  container via `docker compose exec` — pass the service name), `app`
  (`start|stop|restart|logs|ps [dir]` — manage a svc/web project via its own
  compose; `start` ensures proxy+dns+network then `up --build -d`; leaves shared
  LDS running),  `new` (scaffold a project: `php` = plain mass-vhost
  folder under `PHP_PROJECTS_PATH`; `hop` = ETL project folder under
  `HOP_PROJECTS_PATH` with project-config.json + metadata/pipelines/workflows dirs;
  everything else copies
  `templates/<role>-template-<tech>` into that tech's `*_PROJECTS_PATH` and
  rewrites name/container_name/host), `up`, `down` (removes containers), `stop`
  (`compose stop` — keeps containers for fast resume), `rm`, `start`, `logs`,
  `kafka-topics` (provisions `KAFKA_TOPICS`; auto-run by `up` for the kafka
  profile), `mysql-init` (creates the `app` database + `app` user — the DHI mysql
  entrypoint, unlike the official image, ignores `MYSQL_DATABASE`/`MYSQL_USER`/
  initdb.d, so this does it; auto-run by `up` for mysql/all; idempotent),
  `mongo-init` (initiates the single-node replica set `rs0` + creates
  the root/app users via the localhost exception + materializes the `app` db;
  auto-run by `up` for mongo/all;
  idempotent), `dbx-seed` (POSTs `configs/dbx/connections.seed.json` to DBX's
  Web API so the stack DBs are auto-listed (no `CONNECTIONS` env, no UI lock);
  skips the DB seeds when connections already exist; also installs the JDBC +
  LDAP Studio + Kafka Studio plugins and the RabbitMQ + Cassandra agent drivers
  (only when missing, retried on the next start) and seeds the LLDAP/OpenLDAP/
  Kafka/RabbitMQ/Valkey/Cassandra connections per name; idempotent, auto-run by
  `up` for dbx/all),
  `hop-register` (registers all folders under `HOP_PROJECTS_PATH` as Hop projects
  in `hop-config.json` via `hop-conf` inside the running container; idempotent,
  auto-run by `up` for hop/all),
  `hop-register` (registers all folders under `HOP_PROJECTS_PATH` as Hop projects
  in `hop-config.json` via `hop-conf` inside the running container; idempotent,
  auto-run by `up` for hop/all),
  `certs` (mints the wildcard `*.test` dev TLS cert into `configs/proxy/certs/`
  via mkcert, else self-signed openssl; auto-run by `up` when `LDS_ENABLE_HTTPS`
  is on and the cert is missing; idempotent unless `--force`),
  `register-connectors`, `connect-plugin` (download+install a Connect plugin into
  the generic worker's `plugins/` dir — known Apache-2.0 connectors by shortname
  `jdbc`/`s3`/`http`/`opensearch`, or any release by URL; restart
  `lds-kafka-connect-generic` to load), `hosts-sync`. `scripts/build/` — `build-bases`,
  `build-php`. Each exists in
  BOTH `.sh` (bash) and `.bat` (Windows cmd); no `.ps1`.
- `templates/` — flat, one folder per template. Role prefix: `svc-template-<x>`
  = API (JSON), `web-template-<x>` = web UI app; most ship as a svc+web pair.
  NATIVE (language's own web tech, code included): `go` (net/http), `node`
  (http module), `python` (http.server), `java` (Jakarta Servlet on Tomcat/WAR),
  `php` (`web-template-php` — plain front controller on php-fpm/nginx, no
  framework; bare `lds new php` stays the plain mass-vhost folder),
  `rust` (Actix Web 4 in `web-template-rust` — controller-rendered baseline
  with SCSS and vanilla JS; axum in `svc-template-rust` — no Rust stdlib HTTP).
  FRAMEWORK (separate templates): Go — `buffalo`/`beego`; Java —
  `springboot`/`micronaut`/`quarkus`/`vaadin` (vaadin web-only, Flow free core);
  Node — `express`; Python — `flask`/`fastapi` (code-included) + `django`
  (scaffolded); PHP — `laravel`/`symfony`/`codeigniter`/`cakephp` (php-fpm+nginx,
  scaffolded), `slim` (php-fpm+nginx, code-included), `webman` (long-running,
  no nginx, :8787); Rust — `loco` (Loco on Axum + SeaORM, code-included);
  SPA — `angular`/`react` (web-only). JOB role —
  `cron-template-<tech>` (`shell`/`python`/`node`/`go`/`php`/`rust`): CronJob-style via
  supercronic over a `crontab` + `job.*`, logs to stdout, no web port; scaffold
  via `lds new cron-<tech> <name>`; lands in that tech's `*_PROJECTS_PATH`
  (cron-python → `PYTHON_PROJECTS_PATH`, etc.), except `cron-shell` →
  `JOBS_PROJECTS_PATH` (bare `cron` = shell).
  Two Dockerfiles per project: `Dockerfile` (cloud/default — K8s/Fleet builds it)
  and `LDS.Dockerfile` (local — compose uses `build.dockerfile`). supercronic is
  vendored for the cloud image: `lds new cron-*` copies `assets/supersonic/<ver>/`
  into the project as `bin/supercronic` and the cloud `Dockerfile` COPYs it. The
  `LDS.Dockerfile` gets supercronic from the lds/* base (all dev bases now ship
  it) — except `cron-shell` (Alpine), which still vendors it.
  ETL role — `cron-template-hop` and `cron-template-pdi`: Data project
  folders for Apache Hop and Pentaho Data Integration (PDI). Scaffold via
  `lds new cron-hop <name>` or `lds new cron-pdi <name>` (also bare `hop`/`pdi`);
  lands in `HOP_PROJECTS_PATH`. Contains `project-config.json` + `metadata/`,
  `pipelines/`, `workflows/`, `datasets/` subdirectories. These are DATA folders
  (not cron jobs) — no supercronic, no Dockerfiles. Hop projects are registered
  automatically via `hop-conf` on `lds up hop`; PDI projects are just data folders
  (PDI reads from disk directly).
  BI role — `web-template-superset` and `web-template-powerbi`: BI dashboard
  project folders. Scaffold via `lds new web-superset <name>` or
  `lds new web-powerbi <name>` (also bare `superset`/`powerbi`); lands in
  `SUPERSET_PROJECTS_PATH` (default `data/superset/`). Superset metadata lives
  in the shared Postgres (`lds_superset`); `data/superset/` keeps config, cache
  and the scaffolded project exports.
  PHP-fpm frameworks put
  the fpm `app` on a per-project `internal` network and nginx bridges to
  `lds-network` (avoids `app` alias collisions). `web-template-php` is the
  native code-included PHP web template (single `lds/php` container, `public/`
  docroot, `config/` + `bootstrap/` + `src/` + `templates/` at the project
  root, `php cli.php migrate|make`). Java Servlet templates don't hot-reload
  (rebuild); `mvn exec:java` runs `migrate`/`make`. Each is a
  standalone project with its own compose + `VIRTUAL_HOST`, on external lds-network.
- `docs/en`, `docs/id` — bilingual docs, modular numbered files
  (`01-overview.md` … `19-using-services.md`) with a `README.md` index in each,
  plus a `services/<group>/<profile>.md` page per profile (groups: `platform`,
  `databases`, `messaging`, `admin-ui`, `data-tools`, `quality`, `identity`,
  `observability`, `apps`). Chapter 19 is the integration guide: host vs
  in-network addresses, credentials, Grafana metrics/logs/traces, Keycloak OIDC,
  Meilisearch, S3, SMTP and the checklist for adding a new service. Adding a
  profile means adding its page there (and `docs.php` lists it automatically -
  it scans subdirectories and shows them as the grouped **Services** menu).
  Root `CONTRIBUTING.md` / `SECURITY.md` are the GitHub-facing mirrors of
  chapters 16/17 (issue/PR templates, Dependabot and the private-vulnerability
  reporting link live under `.github/`).

## Profiles

`proxy` `php` `mysql` `mariadb` `mssql` `oracle` `postgres` `mongo` `redis`
`valkey` `memcached` `cassandra` `rabbitmq` `kafka` `phpcacheadmin` `dbx` `drawdb` `hop` `superset`
`metabase` `hoppscotch` `plane`
`duckdb` `trino` `semgrep` `sherlock` `zap` `trivy` `sonarqube` `crg` `vaultwarden` `mail` `penpot`
`instatic` `analytics` `tasks` `wiki` `openwa` `rustfs` `headlessx` `playwright`
`erpnext` `soketi` `centrifugo` `mqtt` `snapotter` `imgcompress` `drawio` `lldap`
`openldap` `monitoring` `all`

`phpcacheadmin` and `dbx` are the two web admin UIs, each on its OWN profile
(no `tools` umbrella — toggle them independently): **phpCacheAdmin** (`cache.test`
/ :4500, Redis+Valkey+Memcached) and **DBX** (`db.test` / :4501, 100+ engines,
pre-seeded with the stack's MySQL/MariaDB/Postgres/MongoDB/SQL Server/Oracle,
open UI via `DBX_DISABLE_PASSWORD=1`). They need the matching data profile (and
`proxy` for the `.test` URL) running to be useful.

`soketi` / `centrifugo` / `mqtt` = realtime / pub-sub WebSocket brokers (host ports
`444x`), all **off by default** and **stateless** (no volume → no disk creep), each
mem/cpu-capped. They speak DIFFERENT client protocols and are not interchangeable:
**Soketi** = Pusher protocol (Laravel Reverb/Echo + pusher-js compatible, headless,
:4440); **Centrifugo** = raw WebSocket channels + admin UI (Centrifuge JS SDK,
`centrifugo.test` / :4441, runs in dev `--*_insecure` mode); **MQTT** = Mosquitto
broker + MQTTX web client (MQTT.js/Paho clients, native MQTT :4442, MQTT-over-
WebSocket :4443, browser client `mqtt.test` / :4444 — a client UI, not a broker
dashboard). One broker serves unlimited channels/topics.

Data tools (all **off by default**, own profiles): **DrawDB** = browser ER/schema
designer (`drawdb`, :4502 — open at `localhost:4502`, NOT `drawdb.test`: it needs
`crypto.randomUUID` which requires a secure context). **Apache Hop** = ETL designer
(`hop`, `hop.test` / :4503, image `apache/hop-web` Tomcat — NOT `apache/hop`
hop-server; no login, served at `/ui`; session timeout disabled; MySQL Connector/J
added via `assets/jdbc/` single-file mount since it's not bundled;
project data bind-mounted to `data/hop/` so pipelines/workflows are
accessible on disk; folder-per-project via `HOP_PROJECTS_PATH` — each subfolder
is a Hop project registered automatically via `hop-conf` on `lds up hop`).
**Apache Superset** = BI (`superset`, `superset.test` / :4504, DHI image, nonroot,
self-init via venv python, admin/admin, metadata in shared Postgres
`lds_superset` via `POSTGRES_INIT_SPECS`; `data/superset/` keeps config/cache/
projects).
**Metabase** = simpler BI alternative (`metabase`, `metabase.test` / :4541,
official upstream image, AGPL-3.0, first-run setup wizard — no default login,
app DB in shared Postgres `lds_metabase`; `data/metabase/` holds the legacy H2
file only).
**Hoppscotch** = self-hosted API client / Postman alternative (`hoppscotch`,
`hoppscotch.test` / :4542, MIT Community Edition, ONE AIO container in subpath
mode — app `/`, admin `/admin`, backend `/backend`; app DB `lds_hoppscotch` in
the shared postgres via POSTGRES_INIT_SPECS, Prisma migrations by the
`hoppscotch-migrate` one-shot on every `up`; email magic links land in Mailpit
(`mail` profile), OAuth client IDs go in the `/admin` onboarding).
**Plane** = open-source project management, Jira/Linear alternative (`plane`,
`plane.test` / :4543, AGPL-3.0 Community Edition — vendor CE stack of 13
services: frontend/space/admin/live + api + celery worker/beat + one-shot
migrator (its exited container is auto-removed by the `up` hooks after each
successful run) + a caddy edge named
`plane-proxy` — NOT `proxy`, that alias belongs to the LDS edge router; DB/
.cache/broker/object-storage are shared (Postgres `lds_plane`, Redis DB 0,
RabbitMQ, RustFS `uploads` bucket); first visit runs the setup wizard).
**Semgrep** = SAST, two services: `semgrep` (self-contained findings dashboard,
`semgrep.test` / :4505 — severity tiles + rule/file/tag breakdowns and facet
filters, expandable findings with snippets, printable full report) + `semgrep-scan`
(pinned `semgrep/semgrep` CLI, its own run-only profile so it never auto-starts);
`SEMGREP_RULES` is a comma list (one `--config` each, default
`p/default,p/security-audit`), plus `SEMGREP_SEVERITY` and `SEMGREP_ERROR=1`
(exit 1 on findings). `lds tools semgrep [path]` scans via `docker run` and
writes `data/semgrep/reports/report.sarif`, shown by the dashboard.
**Sherlock** = public username search (`sherlock.test` / :4550): the official
`sherlock/sherlock` CLI image with an LDS web interface; one web job at a time,
reports in `data/sherlock/jobs/`. `lds tools sherlock <username> [options...]`
runs the CLI separately, with output in `data/sherlock/` by default. Searches
contact external sites; the unauthenticated UI must remain on trusted networks.
**SonarQube** = code quality (bugs/smells/coverage/quality gates): `sonarqube`
server at `sonarqube.test` / :4544 (rolling `community` tag, DB `lds_sonarqube`
in shared postgres — so `postgres` is in the sonarqube profile chain, ES bootstrap
checks disabled for Docker Desktop) + one-shot `sonar-scanner` image (own
`sonar-scanner` profile, never auto-starts). UI browsing is login-free by default
(`SONARQUBE_FORCE_AUTH=false` → forced auth off, anonymous read-only; admin
actions + scans still authenticate). `lds tools sonar [path] [key]` waits for
the server, resolves a scanner token (env/file accepted only if the server
validates it — stale/foreign values are ignored), runs the scanner on
`lds-network` (key: `[key]` arg > `SONAR_PROJECT_KEY` from `.env` > folder
name; a key inherited from the shell env is ignored with a note, since stale
terminals would otherwise silently retarget scans); `token` refreshes the cache
and `reset` restores admin/admin
(documented recovery SQL) after a UI password change. `sonarqube-init`
reconciles the admin password with `SONAR_ADMIN_PASSWORD` on every `up`
(applies it while the DB still has the default; warns on drift — the policy
wants 12+ chars incl. an uppercase letter). The control panel serves a
printable FULL report at `http://localhost/sonar-report.php` (project picker →
gate, ratings, every measure, every issue, hotspots, per-file metrics, duplication
groups and the analysis history; Print/Save-as-PDF or Download HTML — Community
has no built-in export; reads the Web API anonymously).
**CRG** (code-review-graph) = AI code-intelligence, same split: `crg` viewer at
`crg.test` / :4530 + one-shot `lds/crg` scanner image (built from `configs/crg`;
upstream ships no image) invoked by `lds tools crg <path>` → interactive D3 HTML
in `data/crg/reports/<name>/`. The graph DB lives inside the scanned repo
(`.code-review-graph/`, auto-gitignored → incremental re-scans); the optional MCP
server + embeddings run on the host (`pip install code-review-graph`).

**ZAP** + **Trivy** = the vulnerability scanners. **ZAP** = DAST (OWASP Top 10)
against RUNNING apps: the desktop UI in the browser (WebSwing) at `zap.test` /
:4510 (UI) + :4512 (ZAP proxy/API), command `zap-webswing.sh`, bind-mounted
runtime data at `data/zap/` (`/zap/wrk` + `/home/zap`). It resolves `*.test` through a SECOND dnsmasq view inside the
`dns` container (10.99.0.53 on the compose-defined `lds-dnsnet` network) that
answers `*.test` with the PROXY container IP (the host-facing view still answers
127.0.0.1), so ZAP can scan local apps from inside the network. **Trivy** = CVE/SCA
of containers/filesystems/deps, mirroring the semgrep split: `trivy` viewer at
`trivy.test` / :4511 + one-shot `trivy-scan` (own profile, never auto-starts),
invoked by `lds tools trivy [path]` / `lds tools trivy image <name>` → HTML
report served by the viewer; the vuln DB is cached in `data/trivy/cache`.
**OpenVAS** = deep DAST as an OUT-OF-STACK companion (NOT a profile/service in
this compose): vendored Greenbone CE stack in `configs/openvas/` (compose.yaml +
compose.lds.yml overlay, ~18 containers, data bind-mounted to `data/openvas/`),
managed by `lds openvas <start|stop|restart|logs|ps|pull>`. UI `localhost:9392`
(admin/admin) + TLS :8943; overlay joins the web container to `lds-network`
(→ `openvas.test` via the proxy) and the scanner to `lds-dnsnet` (10.99.0.53) so
`*.test` targets scan directly. Heavy (~4+ GB RAM, feed sync 20-60+ min first
boot).
**Instatic** = self-hosted visual CMS / website builder (`instatic.test` /
:4528, admin at `/admin`; SQLite + uploads in `data/instatic/`; official image,
pre-1.0). **ERPNext** = full ERP suite on Frappe (`erpnext.test` / :4529) — DB on
the shared `postgres` by default (`ERPNEXT_DB_TYPE=postgres`) or `mariadb` via
`ERPNEXT_DB_TYPE=mariadb`, queues on shared `redis` logical DBs 5/6; ~8 services +
two one-shot bootstraps, **heavy** (~3-6 GB RAM, multi-GB pulls).

Utilities (all **off by default**, own profiles): **SnapOtter** = file-
processing platform (300+ convert/compress/OCR/AI tools over images, video,
audio, PDF, docs; `snapotter`, `snapotter.test` / :4538 — shares the stack's
`postgres` (`lds_snapotter` via `POSTGRES_INIT_SPECS`) + `redis` logical
DB 7 (BullMQ), files + AI models in `data/snapotter/`, no login by default
(`AUTH_ENABLED=false`, flip `SNAPOTTER_AUTH_ENABLED` for admin/admin),
telemetry off (`SNAPOTTER_TELEMETRY=0` kills PostHog + Sentry egress)).
**ImgCompress** = image toolbox (`imgcompress`, `imgcompress.test` / :4539,
70+ formats · bulk compress · image-to-PDF · local-AI background removal,
hardened DHI-based single container, stateless). **draw.io** =
self-hosted diagramming (`drawio`, `drawio.test` / :4535, dashboard links it
with `?offline=1&https=0` so diagrams never leave the browser). **LLDAP** =
lightweight LDAP directory (`lldap`, raw LDAP :4537 — web UI kept internal,
NOT proxied; login `admin`/`adminadmin` (LLDAP enforces 8+ chars), SQLite in
`data/lldap/`). **OpenLDAP** = standards-compliant LDAP server (`openldap`,
LDAP :4540, no UI at all — manage via DBX; first-boot bootstrap from
`configs/openldap/`, data in `data/openldap/`). **Monitoring** =
Prometheus + Grafana in ONE profile (`monitoring`: `prometheus.test` / :4533
+ `grafana.test` / :4532, anonymous Admin — no login (`GRAFANA_ANONYMOUS`),
no phone-home; scrape jobs in
`configs/prometheus/prometheus.yml`, Grafana datasource auto-provisioned;
named volumes `prometheus-data` / `grafana-data`). Two static tools need NO
profile — they're served from the control panel itself at `/tools/diff/`
(side-by-side rich-text diff) and `/tools/palette/` (Coolors-style palettes).

**HeadlessX** = undetected browser automation platform (web `headlessx.test` /
:4515, API/MCP :4516, sidecars :4517/:4519) — built from source at
`data/headlessx`, reuses shared `postgres` + `redis`. **Playwright** = E2E test
runner (warm container, browsers preinstalled) + report viewer at
`playwright.test` / :4526 (UI Mode :4527); driven by `lds playwright` / `lds e2e` /
`lds tools playwright`.

Full detail: the per-service pages under `docs/en/services/` (indexed by
`docs/en/15-data-tools.md`). The `http://localhost` control panel
(`configs/web/dashboard/index.php`, served from `/var/lds-dashboard` outside the
project path) links every tool/project with live status - there is no
`__dashboard.test`. Its **`/docs.php`** page renders this repo's whole bilingual
handbook (`docs/{en,id}/*.md`, bind-mounted read-only at `/var/lds-docs`) with a
chapter sidebar, per-page TOC, prev/next and an EN/ID switch; markdown is turned
into HTML by the vendored single-file Parsedown
(`configs/web/dashboard/lib/parsedown.php`, MIT - patched for PHP 8.4's implicit-
nullable deprecation), raw HTML tables in the docs pass through untouched, and
rendered pages are cached in `sys_get_temp_dir()` keyed by mtime. nginx needs no
route (any `*.php` under the dashboard root already reaches php-fpm). Chapter 18
(`18-credits.md`) is the third-party attribution page (every image, tool and
pinned version + license); the dashboard header **Credits** button and the
About page's **Credits** card link straight to `/docs.php?doc=18-credits`, and
`README.md` indexes in `docs/{en,id}/` list it as entry 18.

### Default run-set (`LDS_ENABLE_*` toggles)

`.env` defines one independent boolean toggle per profile —
`LDS_ENABLE_<PROFILE>=true|false` (e.g. `LDS_ENABLE_MYSQL=true`). Defaults to
`proxy`, `php`, `mysql`, `dbx` on; everything else off. `lds up` / `lds start` with **no
profile args** start exactly the set whose toggle is `true`; passing explicit
profiles (`lds up kafka`) ignores all toggles and starts only those. `up.sh` /
`up.bat` walk the canonical profile list and read each `LDS_ENABLE_<UPPER>` from
`.env` directly (we intentionally do NOT export `COMPOSE_PROFILES`, which Compose
would silently union with `--profile` flags and pollute scoped `up <profile>`
calls). If every toggle is false → falls back to `all`. To make a realtime
broker a default, flip its toggle (e.g. `LDS_ENABLE_SOKETI=true`). `proxy` has
its own toggle for running the edge proxy + DNS without PHP (when `php` is on,
proxy comes along regardless, since both live in the `php` profile).

## Conventions

- Container names prefixed `lds-`.
- All env via `${VAR:-default}`; healthchecks on every long-running service.
- **Docker Hardened Images (DHI):** base images, the DB services, and the dns
  image all come from DHI under `${DHI_REGISTRY:-dhi.io}`. Bases use the `-dev`
  flavor (shell + toolchain) and the Alpine line (`alpine3.24-dev`, php on
  `alpine-base:3.24-dev`). The DB services use the plain hardened runtime flavor
  (no `-dev` — not modified; their CLIs/`pg_isready`/`mysqladmin` keep the
  healthchecks working): `postgres`/`redis` on `*-alpine3.24`, `mysql`/`memcached`
  on `*-debian13` (DHI ships no Alpine variant for those two). **Mongo** is the
  exception — its runtime is mongod-only (no `mongosh`/shell), but it needs the
  shell (keyfile gen) + `mongosh` (`mongo-init` users + healthcheck), so it uses
  the `-dev` flavor (`mongodb:8.3-debian13-dev`). The dns image
  builds FROM `dhi.io/alpine-base:3.24-dev` (`apk`-installs dnsmasq from upstream
  Alpine main). Set `DHI_REGISTRY` in `.env` to repoint the namespace.
- `TZ=Asia/Jakarta`.
- Kafka is KRaft (no ZooKeeper): dedicated controller + broker, on **DHI**
  `${DHI_REGISTRY}/kafka:4.3-debian13` (Kafka 4.x). DHI kafka ignores `KAFKA_*`
  env — it reads a fixed `/opt/kafka/config/server.properties`, so the controller
  + broker mount `configs/kafka/{controller,broker}.properties`; `KAFKA_CLUSTER_ID`
  (shared) drives the entrypoint's auto storage-format. Runs as root (the DHI
  image is nonroot uid 65532, which can't write the data volume).
- Two Kafka Connect workers (different images/plugins):
  `connect-debezium` = Debezium image (`quay.io/debezium`, no DHI variant; CDC
  sources, REST host :4423); `connect-generic` = the DHI `kafka` image run as a
  Connect worker (entrypoint → `connect-distributed.sh` + mounted properties; no
  bundled connectors beyond Kafka's built-in MirrorMaker ones — add more with
  `lds connect-plugin <jdbc|s3|http|opensearch|URL>` (drops them into
  `configs/kafka/connect-generic/plugins/`; restart the worker to load),
  REST host :4422). Each uses its own group + state topics. MySQL has binlog/GTID,
  Postgres has logical WAL.
- Schema Registry = Apicurio Registry (Apache 2.0, `apicurio-registry-mem`),
  in-memory. Avro values via Apicurio's Connect converter (the Debezium worker
  sets `ENABLE_APICURIO_CONVERTERS`; converter URL/props are per-connector in
  the `*-connector.json` files). kafka-ui reads schemas via the ccompat API
  (`/apis/ccompat/v7`). No Confluent images remain.
- All three primary DBs are CDC-ready: MySQL binlog/GTID, Postgres logical WAL,
  Mongo a single-node replica set (`rs0`) **with auth** (root + app users, like
  mysql/postgres). Replica set + auth mandates a keyfile (internal auth),
  auto-generated into the `mongo-config` volume on first boot; RS + users
  bootstrapped by `mongo-init`. Uses `dhi.io/mongodb:8.3-debian13-dev` for the
  shell (keyfile) + `mongosh` (users + healthcheck); mongod runs as root (the
  DHI image default — no `docker-entrypoint.sh` wrapper to drop privileges).
- Web = Devilbox-style: nginx mass vhosting + dnsmasq (*.test -> 127.0.0.1).
  Web on host port 80 for clean URLs; needs adapter DNS -> 127.0.0.1 (or run
  hosts-sync.sh). TLD `.test` is referenced in BOTH nginx + dnsmasq configs.
- HTTP by default (no certs). HTTPS is an opt-in overlay, NOT a compose profile:
  `LDS_ENABLE_HTTPS=true` makes `up` layer `docker-compose.https.yml` (TLS on the
  proxy :443 via a wildcard `*.test` cert from `lds certs`) onto the base file.
  `HTTPS_METHOD=noredirect` keeps http+https both live. TLS terminates at the
  proxy; the php/app containers stay http on :80 internally.

## Common commands

```bash
./lds.sh build-bases               # one-time: build lds/* base images
./lds.sh up kafka                  # start a profile
./lds.sh up --rebuild tasks        # start + rebuild service images
./lds.sh start --rebuild tasks     # full reset + rebuild + start
./lds.sh down -v                   # stop + wipe data
./lds.sh ps                        # status of everything
```

## Gotchas

- Set `KAFKA_CLUSTER_ID` before first Kafka start; changing it later requires
  wiping the `kafka-*-data` volumes.
- Schema Registry (Apicurio) / Connect (Debezium + the DHI kafka image) run
  against the DHI kafka broker (4.x). Debezium, Apicurio, and kafka-ui have no
  DHI images, so they stay on `quay.io/debezium` / `apicurio/` / `ghcr.io/kafbat`;
  all are Apache-/open-licensed and tags are env-swappable.
- Cassandra (`cassandra` profile) has no DHI image, so it runs the upstream
  `cassandra:5.0.9` (Apache-2.0). `MAX_HEAP_SIZE`/`HEAP_NEWSIZE` must be set
  (`cassandra-env.sh` sizes the JVM from the HOST's RAM, not `mem_limit`), and
  only CQL (:9042 → host :4413) is published — internode :7000/:7001 and JMX
  :7199 stay internal. First boot formats the volume (~60-120 s).
