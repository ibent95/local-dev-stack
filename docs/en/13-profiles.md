# 13 · Profiles

Every service group sits behind a Compose **profile**, so `docker compose` (and
`lds up`) only start what you ask for. This page describes each profile in
detail: what it starts, the images and ports involved, credentials, volumes, and
when you'd turn it on.

## How profiles are selected

- **Explicit:** `lds up <profile> [<profile> …]` starts exactly those, ignoring
  the toggles below. E.g. `lds up kafka` or `lds up mysql redis`.
- **Default run-set:** `lds up` with **no args** starts every profile whose
  `LDS_ENABLE_<PROFILE>=true` toggle is set in `.env`. Defaults: `proxy`, `php`,
  `mysql`, `dbx` on; everything else off. If every toggle is false →
  falls back to `all`.
- A service can belong to several profiles. `proxy` + `dns` belong to **both**
  `proxy` and `php`, so turning on `php` brings the proxy and DNS along
  automatically.

<table>
<thead>
<tr>
<th>Profile</th>
<th>`.env` toggle</th>
<th>Default</th>
<th>Services started</th>
</tr>
</thead>
<tbody>
<tr>
<td>`proxy`</td>
<td>`LDS_ENABLE_PROXY`</td>
<td>✅</td>
<td>`proxy`, `dns`</td>
</tr>
<tr>
<td>`php`</td>
<td>`LDS_ENABLE_PHP`</td>
<td>✅</td>
<td>`php`, `proxy`, `dns`</td>
</tr>
<tr>
<td>`mysql`</td>
<td>`LDS_ENABLE_MYSQL`</td>
<td>✅</td>
<td>`mysql`</td>
</tr>
<tr>
<td>`mariadb`</td>
<td>`LDS_ENABLE_MARIADB`</td>
<td>❌</td>
<td>`mariadb` — MySQL-compatible fork; also the ERPNext database</td>
</tr>
<tr>
<td>`mssql`</td>
<td>`LDS_ENABLE_MSSQL`</td>
<td>❌</td>
<td>`mssql` — SQL Server 2025 Developer (free for dev; SA password must meet policy)</td>
</tr>
<tr>
<td>`oracle`</td>
<td>`LDS_ENABLE_ORACLE`</td>
<td>❌</td>
<td>`oracle` — Oracle Database Free 23ai (no Oracle account needed via the gvenzl mirror)</td>
</tr>
<tr>
<td>`postgres`</td>
<td>`LDS_ENABLE_POSTGRES`</td>
<td>❌</td>
<td>`postgres`</td>
</tr>
<tr>
<td>`mongo`</td>
<td>`LDS_ENABLE_MONGO`</td>
<td>❌</td>
<td>`mongo`</td>
</tr>
<tr>
<td>`redis`</td>
<td>`LDS_ENABLE_REDIS`</td>
<td>❌</td>
<td>`redis`</td>
</tr>
<tr>
<td>`valkey`</td>
<td>`LDS_ENABLE_VALKEY`</td>
<td>❌</td>
<td>`valkey`</td>
</tr>
<tr>
<td>`memcached`</td>
<td>`LDS_ENABLE_MEMCACHED`</td>
<td>❌</td>
<td>`memcached`</td>
</tr>
<tr>
<td>`cassandra`</td>
<td>`LDS_ENABLE_CASSANDRA`</td>
<td>❌</td>
<td>`cassandra` — Apache Cassandra 5.0 (CQL, wide-column)</td>
</tr>
<tr>
<td>`rabbitmq`</td>
<td>`LDS_ENABLE_RABBITMQ`</td>
<td>❌</td>
<td>`rabbitmq`</td>
</tr>
<tr>
<td>`kafka`</td>
<td>`LDS_ENABLE_KAFKA`</td>
<td>❌</td>
<td>`kafka-controller`, `kafka-broker`, `schema-registry`, `connect-debezium`, `connect-generic`, `kafka-ui`</td>
</tr>
<tr>
<td>`phpcacheadmin`</td>
<td>`LDS_ENABLE_PHPCACHEADMIN`</td>
<td>❌</td>
<td>`phpcacheadmin`</td>
</tr>
<tr>
<td>`dbx`</td>
<td>`LDS_ENABLE_DBX`</td>
<td>✅</td>
<td>`dbx`</td>
</tr>
<tr>
<td>`soketi`</td>
<td>`LDS_ENABLE_SOKETI`</td>
<td>❌</td>
<td>`soketi`</td>
</tr>
<tr>
<td>`centrifugo`</td>
<td>`LDS_ENABLE_CENTRIFUGO`</td>
<td>❌</td>
<td>`centrifugo`</td>
</tr>
<tr>
<td>`mqtt`</td>
<td>`LDS_ENABLE_MQTT`</td>
<td>❌</td>
<td>`mosquitto`, `mqttx`</td>
</tr>
<tr>
<td>`drawdb`</td>
<td>`LDS_ENABLE_DRAWDB`</td>
<td>❌</td>
<td>`drawdb` — DB schema designer (open at `localhost:4502`)</td>
</tr>
<tr>
<td>`hop`</td>
<td>`LDS_ENABLE_HOP`</td>
<td>❌</td>
<td>`hop` — Apache Hop Web (ETL designer)</td>
</tr>
<tr>
<td>`superset`</td>
<td>`LDS_ENABLE_SUPERSET`</td>
<td>❌</td>
<td>`superset` — Apache Superset (BI)</td>
</tr>
<tr>
<td>`metabase`</td>
<td>`LDS_ENABLE_METABASE`</td>
<td>❌</td>
<td>`metabase` — Metabase (BI, first-run setup wizard)</td>
</tr>
<tr>
<td>`hoppscotch`</td>
<td>`LDS_ENABLE_HOPPSCOTCH`</td>
<td>❌</td>
<td>`hoppscotch` — Hoppscotch API client (Postman alternative, MIT CE)</td>
</tr>
<tr>
<td>`plane`</td>
<td>`LDS_ENABLE_PLANE`</td>
<td>❌</td>
<td>`plane` — Plane project management (Jira/Linear alternative, AGPL-3.0 CE; shared Postgres/Redis/RustFS/RabbitMQ)</td>
</tr>
<tr>
<td>`semgrep`</td>
<td>`LDS_ENABLE_SEMGREP`</td>
<td>❌</td>
<td>`semgrep` — findings dashboard (`lds tools semgrep` runs the scan)</td>
</tr>
<tr>
<td>`sherlock`</td>
<td>`LDS_ENABLE_SHERLOCK`</td>
<td>❌</td>
<td>`sherlock` — username search web UI at `sherlock.test` / :4550 and CLI via `lds tools sherlock`</td>
</tr>
<tr>
<td>`zap`</td>
<td>`LDS_ENABLE_ZAP`</td>
<td>❌</td>
<td>`zap` — OWASP ZAP DAST scanner, browser UI at `zap.test` (:4510 UI, :4512 proxy/API)</td>
</tr>
<tr>
<td>`trivy`</td>
<td>`LDS_ENABLE_TRIVY`</td>
<td>❌</td>
<td>`trivy` — report viewer at `trivy.test` (`lds tools trivy` runs the scan)</td>
</tr>
<tr>
<td>`sonarqube`</td>
<td>`LDS_ENABLE_SONARQUBE`</td>
<td>❌</td>
<td>`sonarqube` — code-quality server at `sonarqube.test` (:4544, quality gates; `lds tools sonar` runs the scan; needs `postgres`)</td>
</tr>
<tr>
<td>`crg`</td>
<td>`LDS_ENABLE_CRG`</td>
<td>❌</td>
<td>`crg` — code-review-graph viewer at `crg.test` (`lds tools crg &lt;path&gt;` runs the scan)</td>
</tr>
<tr>
<td>`analytics`</td>
<td>`LDS_ENABLE_ANALYTICS`</td>
<td>❌</td>
<td>`analytics-api`, `analytics-ui` — Nuxt/Vue reactive analytics</td>
</tr>
<tr>
<td>`vaultwarden`</td>
<td>`LDS_ENABLE_VAULTWARDEN`</td>
<td>❌</td>
<td>`vaultwarden` — password manager</td>
</tr>
<tr>
<td>`mail`</td>
<td>`LDS_ENABLE_MAIL`</td>
<td>❌</td>
<td>`mailpit` — local SMTP sink + web inbox</td>
</tr>
<tr>
<td>`penpot`</td>
<td>`LDS_ENABLE_PENPOT`</td>
<td>❌</td>
<td>`penpot-frontend`, `penpot-backend`, `penpot-exporter` — collaborative design</td>
</tr>
<tr>
<td>`instatic`</td>
<td>`LDS_ENABLE_INSTATIC`</td>
<td>❌</td>
<td>`instatic` — self-hosted visual CMS / website builder at `instatic.test`</td>
</tr>
<tr>
<td>`duckdb`</td>
<td>`LDS_ENABLE_DUCKDB`</td>
<td>❌</td>
<td>`duckdb` — embedded OLAP engine (CLI only, exec into container)</td>
</tr>
<tr>
<td>`trino`</td>
<td>`LDS_ENABLE_TRINO`</td>
<td>❌</td>
<td>`trino`, `hive-metastore` — distributed SQL query engine (official images)</td>
</tr>
<tr>
<td>`tasks`</td>
<td>`LDS_ENABLE_TASKS`</td>
<td>❌</td>
<td>`tasks-api`, `tasks-ui` — Angular project management</td>
</tr>
<tr>
<td>`wiki`</td>
<td>`LDS_ENABLE_WIKI`</td>
<td>❌</td>
<td>`wiki-api`, `wiki-ui` — Next.js documentation</td>
</tr>
<tr>
<td>`openwa`</td>
<td>`LDS_ENABLE_OPENWA`</td>
<td>❌</td>
<td>`openwa` — WhatsApp API server (reuses shared `postgres` + `redis`)</td>
</tr>
<tr>
<td>`rustfs`</td>
<td>`LDS_ENABLE_RUSTFS`</td>
<td>❌</td>
<td>`rustfs` — self-hosted file sharing (API + console)</td>
</tr>
<tr>
<td>`headlessx`</td>
<td>`LDS_ENABLE_HEADLESSX`</td>
<td>❌</td>
<td>`headlessx-api`, `headlessx-worker`, `headlessx-web`, `headlessx-html-to-md`, `headlessx-yt-engine` — undetected browser automation (built from `data/headlessx`)</td>
</tr>
<tr>
<td>`playwright`</td>
<td>`LDS_ENABLE_PLAYWRIGHT`</td>
<td>❌</td>
<td>`playwright`, `playwright-report` — End-To-End test runner (official image) + HTML report viewer</td>
</tr>
<tr>
<td>`erpnext`</td>
<td>`LDS_ENABLE_ERPNEXT`</td>
<td>❌</td>
<td>`erpnext-*` — full ERP suite on Frappe, DB on the shared `postgres` (or `mariadb` via `ERPNEXT_DB_TYPE`); **heavy** (~3-6 GB RAM, multi-GB pulls)</td>
</tr>
<tr>
<td>`snapotter`</td>
<td>`LDS_ENABLE_SNAPOTTER`</td>
<td>❌</td>
<td>`snapotter` — file-processing platform (convert · OCR · AI, 300+ tools) at `snapotter.test`; shares `postgres` + `redis`</td>
</tr>
<tr>
<td>`imgcompress`</td>
<td>`LDS_ENABLE_IMGCOMPRESS`</td>
<td>❌</td>
<td>`imgcompress` — image toolbox (70+ formats · bulk compress · AI bg removal) at `imgcompress.test`</td>
</tr>
<tr>
<td>`drawio`</td>
<td>`LDS_ENABLE_DRAWIO`</td>
<td>❌</td>
<td>`drawio` — self-hosted draw.io diagramming at `drawio.test`</td>
</tr>
<tr>
<td>`lldap`</td>
<td>`LDS_ENABLE_LLDAP`</td>
<td>❌</td>
<td>`lldap` — lightweight LDAP directory (LDAP `:4537`; web UI not exposed — manage via DBX or LDAP tools)</td>
</tr>
<tr>
<td>`openldap`</td>
<td>`LDS_ENABLE_OPENLDAP`</td>
<td>❌</td>
<td>`openldap` — standards-compliant OpenLDAP server (LDAP `:4540`, no web UI — manage via DBX)</td>
</tr>
<tr>
<td>`search`</td>
<td>`LDS_ENABLE_SEARCH`</td>
<td>❌</td>
<td>`meilisearch` — instant search + admin dashboard, no login in dev (`meili.test` / `:4545`)</td>
</tr>
<tr>
<td>`keycloak`</td>
<td>`LDS_ENABLE_KEYCLOAK`</td>
<td>❌</td>
<td>`keycloak` (+ shared `postgres`) — OIDC/OAuth2 issuer at `auth.test` / `:4546`, federates the `lldap` directory</td>
</tr>
<tr>
<td>`monitoring`</td>
<td>`LDS_ENABLE_MONITORING`</td>
<td>❌</td>
<td>`prometheus`, `grafana`, `cadvisor`, `node-exporter`, `loki`, `alloy`, `tempo`, `otel-collector` — the full metrics · logs · traces loop (`prometheus.test`, `grafana.test`, `loki.test`, `tempo.test`; OTLP `:4317`/`:4318`)</td>
</tr>
<tr>
<td>`all`</td>
<td>—</td>
<td>—</td>
<td>every service above</td>
</tr>
</tbody>
</table>

> **Custom apps** (`analytics`, `tasks`, `wiki`), **data tools** (`drawdb`, `hop`,
> `superset`, `metabase`, `hoppscotch`, `plane`, `semgrep`, `sherlock`, `zap`, `trivy`, `sonarqube`, `crg`, `vaultwarden`, `mail`, `penpot`,
> `instatic`, `openwa`, `rustfs`), the **automation/testing profiles**
> (`headlessx`, `playwright`) and the **utilities** (`snapotter`, `imgcompress`,
> `drawio`, `lldap`, `openldap`, `monitoring`) get their own page —
> see [15 · Dashboard & data tools](15-data-tools.md). The `http://localhost`
> control panel links them all with live status.

---

## Where each profile is documented

Every profile now has its **own page** in the **Services** section of the
sidebar: profile + toggle, image, host and in-network addresses, credentials,
quick-start snippet, data/reset and the gotchas. The table above stays the
master toggle list; the pages are:

| Area | Pages |
| --- | --- |
| Web & proxy | [Proxy & DNS](services/platform/proxy.md) · [PHP multi-project host](services/platform/php.md) |
| Databases | [MySQL](services/databases/mysql.md) · [MariaDB](services/databases/mariadb.md) · [PostgreSQL](services/databases/postgres.md) · [SQL Server](services/databases/mssql.md) · [Oracle](services/databases/oracle.md) · [MongoDB](services/databases/mongo.md) · [Redis](services/databases/redis.md) · [Valkey](services/databases/valkey.md) · [Memcached](services/databases/memcached.md) · [Cassandra](services/databases/cassandra.md) · [DuckDB](services/databases/duckdb.md) · [Trino](services/databases/trino.md) |
| Messaging & realtime | [Kafka](services/messaging/kafka.md) · [RabbitMQ](services/messaging/rabbitmq.md) · [Soketi](services/messaging/soketi.md) · [Centrifugo](services/messaging/centrifugo.md) · [MQTT](services/messaging/mqtt.md) |
| Admin UIs | [DBX](services/admin-ui/dbx.md) · [phpCacheAdmin](services/admin-ui/phpcacheadmin.md) |
| Tools | [15 · Dashboard & data tools](15-data-tools.md) indexes the drawdb / hop / superset / metabase / hoppscotch / plane / scanner / utility profiles |

**How to use any of them from your own project** (host address vs in-network
address, credentials, Grafana metrics/logs/traces, Keycloak OIDC, Meilisearch,
S3 storage, SMTP) is collected in
[19 · Using the stack from your own project](19-using-services.md).

Chapters that stay deep dives of their own: [09 · Kafka + Debezium](09-kafka-debezium.md),
[10 · Seeding databases](10-databases.md), [12 · Ports](12-ports.md).

## `all` — everything

**Toggle:** none — pass it explicitly with `lds up all`, or it's the automatic
fallback when every `LDS_ENABLE_*` toggle is `false`. Every service above joins
the `all` profile, so this starts the entire stack at once. Heavy — only use it
when you really want all of it (or for a quick smoke test).

---

## TLS / certificates — HTTP by default, HTTPS opt-in

**Out of the box there are no certificates** — the edge `proxy` and the `php`
nginx listen on port `80` only, so every `<name>.test`, `cache.test`, `db.test`,
`mqtt.test`, etc. is served over plain **`http://`**. This is the right default
for local dev: zero cert setup, no browser trust prompts, and tools like
Debezium/Connect talk to the brokers and DBs directly over the internal network
anyway.

When you do need HTTPS locally (testing `Secure` cookies, HSTS, service workers,
or an SDK that refuses non-TLS), turn on the **HTTPS overlay** — a single
wildcard cert for `*.test` terminated at the proxy on port `443`:

1. **Mint the dev cert** (once): `lds certs`. It prefers
   [`mkcert`](https://github.com/FiloSottile/mkcert) (installs a trusted local CA
   → no browser warnings); if mkcert isn't installed it falls back to a
   self-signed `openssl` cert (works, but the browser warns until you trust it).
   The cert lands in `configs/proxy/certs/test.{crt,key}` (git-ignored — it
   holds a private key) and its SANs cover `*.test`, `test`, and `localhost`.
   It's named after the TLD so nginx-proxy auto-matches every `<name>.test`
   vhost to it; the php container sets `CERT_NAME=test` so `localhost` and the
   PHP-project catch-all use it too.
2. **Enable the toggle** in `.env`: `LDS_ENABLE_HTTPS=true`.
3. **Restart:** `lds up`. When HTTPS is on *and* a `proxy`/`php` profile is in
   the run-set, `lds up` layers `docker-compose.https.yml` onto the base file —
   adding the `443` listener (`${WEB_HTTPS_PORT}`), the certs mount, and
   `HTTPS_METHOD` — and auto-mints the cert if it's missing. Now
   `https://<name>.test`, `https://cache.test`, etc. all work.

`HTTPS_METHOD=noredirect` (the default) keeps **both** http and https working;
set `HTTPS_METHOD=redirect` in `.env` to force http → https. It's a true overlay:
with `LDS_ENABLE_HTTPS=false` the base stack is byte-for-byte the HTTP-only setup,
so nothing changes until you opt in.

### Troubleshooting `ERR_CERT_AUTHORITY_INVALID`

- **Regenerated the cert but the browser still rejects it?** nginx re-reads cert
  files only on reload — changing the bind-mounted file does **not** restart the
  proxy, so it keeps serving the *old* cert. `lds certs` now reloads `lds-proxy`
  automatically; if you swapped the file by hand, run `lds certs --force` (or
  `docker exec lds-proxy nginx -s reload`). Confirm what's actually served with:
  `echo | openssl s_client -connect 127.0.0.1:443 -servername app.test | openssl x509 -noout -issuer`
  — the issuer should read `mkcert development CA`, not `O=local-dev-stack`
  (the latter is the untrusted self-signed fallback).
- **Using the self-signed fallback** (mkcert wasn't installed when the cert was
  minted) → there is no trusted CA, so every browser warns. Install
  [`mkcert`](https://github.com/FiloSottile/mkcert), then `lds certs --force`.
- **mkcert cert but still untrusted?** The local CA must be in the trust store —
  `mkcert -install` does this (re-run it if needed). Then **fully restart the
  browser** (Chrome/Edge cache cert errors per session; a hard refresh isn't
  enough). **Firefox** keeps its *own* trust store — mkcert only adds the CA to
  it when NSS tools are present, otherwise trust the CA in Firefox manually.

See [12 · Ports](12-ports.md) for the full host-port map, and
[09 · Kafka + Debezium](09-kafka-debezium.md) for the Kafka stack in depth.
