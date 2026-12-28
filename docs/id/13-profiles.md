# 13 · Profile

Setiap grup layanan berada di belakang sebuah **profile** Compose, sehingga
`docker compose` (dan `lds up`) hanya menjalankan yang Anda minta. Halaman ini
menjelaskan tiap profile secara rinci: apa yang dijalankan, image dan port yang
terlibat, kredensial, volume, dan kapan Anda mengaktifkannya.

## Cara profile dipilih

- **Eksplisit:** `lds up <profile> [<profile> …]` menjalankan tepat itu saja,
  mengabaikan toggle di bawah. Mis. `lds up kafka` atau `lds up mysql redis`.
- **Set default:** `lds up` **tanpa argumen** menjalankan setiap profile yang
  toggle `LDS_ENABLE_<PROFILE>=true`-nya disetel di `.env`. Default: `proxy`,
  `php`, `mysql`, `dbx` aktif; selain itu mati. Jika semua toggle
  `false` → jatuh ke `all`.
- Satu layanan bisa termasuk beberapa profile. `proxy` + `dns` termasuk dalam
  **kedua** profile `proxy` dan `php`, jadi mengaktifkan `php` otomatis ikut
  membawa proxy dan DNS.

<table>
<thead>
<tr>
<th>Profile</th>
<th>Toggle `.env`</th>
<th>Default</th>
<th>Layanan yang dijalankan</th>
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
<td>`mariadb` — fork kompatibel MySQL; juga database ERPNext</td>
</tr>
<tr>
<td>`mssql`</td>
<td>`LDS_ENABLE_MSSQL`</td>
<td>❌</td>
<td>`mssql` — SQL Server 2025 Developer (gratis untuk dev; password SA harus memenuhi kebijakan)</td>
</tr>
<tr>
<td>`oracle`</td>
<td>`LDS_ENABLE_ORACLE`</td>
<td>❌</td>
<td>`oracle` — Oracle Database Free 23ai (tanpa akun Oracle berkat mirror gvenzl)</td>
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
<td>`drawdb` — perancang skema DB (buka di `localhost:4502`)</td>
</tr>
<tr>
<td>`hop`</td>
<td>`LDS_ENABLE_HOP`</td>
<td>❌</td>
<td>`hop` — Apache Hop Web (perancang ETL)</td>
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
<td>`metabase` — Metabase (BI, setup wizard saat pertama kali)</td>
</tr>
<tr>
<td>`hoppscotch`</td>
<td>`LDS_ENABLE_HOPPSCOTCH`</td>
<td>❌</td>
<td>`hoppscotch` — Hoppscotch API client (alternatif Postman, CE MIT)</td>
</tr>
<tr>
<td>`plane`</td>
<td>`LDS_ENABLE_PLANE`</td>
<td>❌</td>
<td>`plane` — Plane manajemen proyek (alternatif Jira/Linear, CE AGPL-3.0; Postgres/Redis/RustFS/RabbitMQ bersama)</td>
</tr>
<tr>
<td>`semgrep`</td>
<td>`LDS_ENABLE_SEMGREP`</td>
<td>❌</td>
<td>`semgrep` — dashboard temuan (`lds tools semgrep` menjalankan scan)</td>
</tr>
<tr>
<td>`sherlock`</td>
<td>`LDS_ENABLE_SHERLOCK`</td>
<td>❌</td>
<td>`sherlock` — UI pencarian username di `sherlock.test` / :4550 dan CLI via `lds tools sherlock`</td>
</tr>
<tr>
<td>`zap`</td>
<td>`LDS_ENABLE_ZAP`</td>
<td>❌</td>
<td>`zap` — pemindai DAST OWASP ZAP, UI browser di `zap.test` (:4510 UI, :4512 proxy/API)</td>
</tr>
<tr>
<td>`trivy`</td>
<td>`LDS_ENABLE_TRIVY`</td>
<td>❌</td>
<td>`trivy` - viewer laporan di `trivy.test` (`lds tools trivy` menjalankan scan)</td>
</tr>
<tr>
<td>`sonarqube`</td>
<td>`LDS_ENABLE_SONARQUBE`</td>
<td>❌</td>
<td>`sonarqube` - server kualitas kode di `sonarqube.test` (:4544, quality gate; `lds tools sonar` menjalankan scan; butuh `postgres`)</td>
</tr>
<tr>
<td>`crg`</td>
<td>`LDS_ENABLE_CRG`</td>
<td>❌</td>
<td>`crg` — viewer code-review-graph di `crg.test` (`lds tools crg &lt;path&gt;` menjalankan scan)</td>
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
<td>`instatic` — visual CMS / website builder self-hosted di `instatic.test`</td>
</tr>
<tr>
<td>`duckdb`</td>
<td>`LDS_ENABLE_DUCKDB`</td>
<td>❌</td>
<td>`duckdb` — mesin OLAP embedded (CLI saja, exec ke container)</td>
</tr>
<tr>
<td>`trino`</td>
<td>`LDS_ENABLE_TRINO`</td>
<td>❌</td>
<td>`trino`, `hive-metastore` — mesin query SQL terdistribusi (image resmi)</td>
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
<td>`openwa` — server API WhatsApp (reuse `postgres` + `redis` bersama)</td>
</tr>
<tr>
<td>`rustfs`</td>
<td>`LDS_ENABLE_RUSTFS`</td>
<td>❌</td>
<td>`rustfs` — berbagi file self-hosted (API + console)</td>
</tr>
<tr>
<td>`headlessx`</td>
<td>`LDS_ENABLE_HEADLESSX`</td>
<td>❌</td>
<td>`headlessx-api`, `headlessx-worker`, `headlessx-web`, `headlessx-html-to-md`, `headlessx-yt-engine` — automasi browser anti-deteksi (dibangun dari `data/headlessx`)</td>
</tr>
<tr>
<td>`playwright`</td>
<td>`LDS_ENABLE_PLAYWRIGHT`</td>
<td>❌</td>
<td>`playwright`, `playwright-report` — runner tes End-To-End (image resmi) + viewer laporan HTML</td>
</tr>
<tr>
<td>`erpnext`</td>
<td>`LDS_ENABLE_ERPNEXT`</td>
<td>❌</td>
<td>`erpnext-*` — paket ERP lengkap di atas Frappe, DB di `postgres` bersama (atau `mariadb` via `ERPNEXT_DB_TYPE`); **berat** (~3-6 GB RAM, pull multi-GB)</td>
</tr>
<tr>
<td>`snapotter`</td>
<td>`LDS_ENABLE_SNAPOTTER`</td>
<td>❌</td>
<td>`snapotter` — platform pemrosesan file (konversi · OCR · AI, 300+ tool) di `snapotter.test`; berbagi `postgres` + `redis`</td>
</tr>
<tr>
<td>`imgcompress`</td>
<td>`LDS_ENABLE_IMGCOMPRESS`</td>
<td>❌</td>
<td>`imgcompress` — toolbox gambar (70+ format · kompres massal · hapus latar AI) di `imgcompress.test`</td>
</tr>
<tr>
<td>`drawio`</td>
<td>`LDS_ENABLE_DRAWIO`</td>
<td>❌</td>
<td>`drawio` — draw.io diagram mandiri di `drawio.test`</td>
</tr>
<tr>
<td>`lldap`</td>
<td>`LDS_ENABLE_LLDAP`</td>
<td>❌</td>
<td>`lldap` — direktori LDAP ringan (LDAP `:4537`; web UI tidak diekspos — kelola via DBX atau tool LDAP)</td>
</tr>
<tr>
<td>`openldap`</td>
<td>`LDS_ENABLE_OPENLDAP`</td>
<td>❌</td>
<td>`openldap` — server OpenLDAP standar (LDAP `:4540`, tanpa web UI — kelola via DBX)</td>
</tr>
<tr>
<td>`search`</td>
<td>`LDS_ENABLE_SEARCH`</td>
<td>❌</td>
<td>`meilisearch` — pencarian instan + dashboard admin, tanpa login di dev (`meili.test` / `:4545`)</td>
</tr>
<tr>
<td>`keycloak`</td>
<td>`LDS_ENABLE_KEYCLOAK`</td>
<td>❌</td>
<td>`keycloak` (+ `postgres` bersama) — issuer OIDC/OAuth2 di `auth.test` / `:4546`, mem-*federate* direktori `lldap`</td>
</tr>
<tr>
<td>`monitoring`</td>
<td>`LDS_ENABLE_MONITORING`</td>
<td>❌</td>
<td>`prometheus`, `grafana`, `cadvisor`, `node-exporter`, `loki`, `alloy`, `tempo`, `otel-collector` — loop metrik · log · trace lengkap (`prometheus.test`, `grafana.test`, `loki.test`, `tempo.test`; OTLP `:4317`/`:4318`)</td>
</tr>
<tr>
<td>`all`</td>
<td>—</td>
<td>—</td>
<td>semua layanan di atas</td>
</tr>
</tbody>
</table>

> **Aplikasi kustom** (`analytics`, `tasks`, `wiki`), **tool data** (`drawdb`,
> `hop`, `superset`, `metabase`, `hoppscotch`, `plane`, `semgrep`, `sherlock`, `zap`, `trivy`, `sonarqube`, `crg`, `vaultwarden`, `mail`,
> `penpot`, `instatic`, `openwa`, `rustfs`), **profile automasi/pengujian**
> (`headlessx`, `playwright`) serta **utilitas** (`snapotter`, `imgcompress`,
> `drawio`, `lldap`, `openldap`, `monitoring`) punya halaman sendiri —
> lihat [15 · Dashboard & data tools](15-data-tools.md). Panel kontrol di
> `http://localhost` menautkan semuanya lengkap dengan status langsung.

---

## Halaman untuk setiap profile

Setiap profile kini punya **halaman sendiri** di bagian **Layanan** pada
sidebar: profile + toggle, image, alamat host dan alamat di dalam network,
kredensial, snippet mulai cepat, data/reset, dan catatan jebakannya. Tabel di
atas tetap menjadi daftar toggle utama; halamannya:

| Area | Halaman |
| --- | --- |
| Web & proxy | [Proxy & DNS](services/platform/proxy.md) · [Host PHP multi-project](services/platform/php.md) |
| Database | [MySQL](services/databases/mysql.md) · [MariaDB](services/databases/mariadb.md) · [PostgreSQL](services/databases/postgres.md) · [SQL Server](services/databases/mssql.md) · [Oracle](services/databases/oracle.md) · [MongoDB](services/databases/mongo.md) · [Redis](services/databases/redis.md) · [Valkey](services/databases/valkey.md) · [Memcached](services/databases/memcached.md) · [Cassandra](services/databases/cassandra.md) · [DuckDB](services/databases/duckdb.md) · [Trino](services/databases/trino.md) |
| Messaging & realtime | [Kafka](services/messaging/kafka.md) · [RabbitMQ](services/messaging/rabbitmq.md) · [Soketi](services/messaging/soketi.md) · [Centrifugo](services/messaging/centrifugo.md) · [MQTT](services/messaging/mqtt.md) |
| UI admin | [DBX](services/admin-ui/dbx.md) · [phpCacheAdmin](services/admin-ui/phpcacheadmin.md) |
| Tool | [15 · Dashboard & data tools](15-data-tools.md) memuat indeks profile drawdb / hop / superset / metabase / hoppscotch / plane / scanner / utilitas |

**Cara memakai semuanya dari project Anda sendiri** (alamat host vs alamat di
dalam network, kredensial, metrics/log/trace Grafana, OIDC Keycloak, Meilisearch,
storage S3, SMTP) dikumpulkan di
[19 · Memakai service LDS dari project](19-using-services.md).

Bab yang tetap menjadi panduan mendalam: [09 · Kafka + Debezium](09-kafka-debezium.md),
[10 · Seeding database](10-databases.md), [12 · Ports](12-ports.md).

## `all` — semuanya

**Toggle:** tidak ada — berikan eksplisit dengan `lds up all`, atau ini menjadi
fallback otomatis saat semua toggle `LDS_ENABLE_*` bernilai `false`. Setiap
layanan di atas termasuk profile `all`, jadi ini menjalankan seluruh stack
sekaligus. Berat — pakai hanya saat Anda benar-benar menginginkan semuanya (atau
untuk smoke test cepat).

---

## TLS / sertifikat — default HTTP, HTTPS opt-in

**Secara default tidak ada sertifikat** — `proxy` edge dan nginx `php` hanya
mendengarkan di port `80`, jadi setiap `<nama>.test`, `cache.test`, `db.test`,
`mqtt.test`, dst. dilayani melalui **`http://`** biasa. Ini default yang tepat
untuk dev lokal: tanpa setup sertifikat, tanpa prompt trust browser, dan tool
seperti Debezium/Connect bicara ke broker dan DB langsung lewat jaringan internal.

Saat Anda memang butuh HTTPS lokal (menguji cookie `Secure`, HSTS, service
worker, atau SDK yang menolak non-TLS), aktifkan **overlay HTTPS** — satu
sertifikat wildcard untuk `*.test` yang diterminasi di proxy pada port `443`:

1. **Buat cert dev** (sekali): `lds certs`. Lebih memilih
   [`mkcert`](https://github.com/FiloSottile/mkcert) (memasang CA lokal terpercaya
   → tanpa peringatan browser); bila mkcert tidak ada, jatuh ke cert self-signed
   `openssl` (berfungsi, tapi browser memperingatkan sampai Anda mempercayainya).
   Cert ada di `configs/proxy/certs/test.{crt,key}` (di-gitignore — berisi
   private key) dengan SAN mencakup `*.test`, `test`, dan `localhost`. Dinamai
   sesuai TLD agar nginx-proxy otomatis mencocokkan setiap vhost `<nama>.test`;
   container php menyetel `CERT_NAME=test` agar `localhost` dan catch-all proyek
   PHP juga memakainya.
2. **Aktifkan toggle** di `.env`: `LDS_ENABLE_HTTPS=true`.
3. **Restart:** `lds up`. Saat HTTPS aktif *dan* ada profile `proxy`/`php` di
   run-set, `lds up` melapisi `docker-compose.https.yml` di atas file dasar —
   menambah listener `443` (`${WEB_HTTPS_PORT}`), mount certs, dan `HTTPS_METHOD`
   — serta otomatis membuat cert bila belum ada. Kini `https://<nama>.test`,
   `https://cache.test`, dst. semua jalan.

`HTTPS_METHOD=noredirect` (default) menjaga **http dan https** tetap jalan; set
`HTTPS_METHOD=redirect` di `.env` untuk memaksa http → https. Ini overlay sejati:
dengan `LDS_ENABLE_HTTPS=false`, stack dasar identik dengan setup hanya-HTTP, jadi
tidak ada yang berubah sampai Anda memilih ikut.

### Mengatasi `ERR_CERT_AUTHORITY_INVALID`

- **Sudah regenerasi cert tapi browser tetap menolak?** nginx hanya membaca ulang
  berkas cert saat reload — mengubah berkas yang di-bind-mount **tidak** me-restart
  proxy, jadi ia tetap menyajikan cert *lama*. `lds certs` kini otomatis me-reload
  `lds-proxy`; jika Anda menukar berkasnya manual, jalankan `lds certs --force`
  (atau `docker exec lds-proxy nginx -s reload`). Cek apa yang benar-benar
  disajikan:
  `echo | openssl s_client -connect 127.0.0.1:443 -servername app.test | openssl x509 -noout -issuer`
  — issuer seharusnya `mkcert development CA`, bukan `O=local-dev-stack`
  (yang terakhir adalah fallback self-signed yang tidak terpercaya).
- **Memakai fallback self-signed** (mkcert belum terpasang saat cert dibuat) →
  tidak ada CA terpercaya, jadi semua browser memperingatkan. Pasang
  [`mkcert`](https://github.com/FiloSottile/mkcert), lalu `lds certs --force`.
- **Cert mkcert tapi tetap tidak terpercaya?** CA lokal harus ada di trust store —
  `mkcert -install` melakukannya (jalankan ulang bila perlu). Lalu **restart penuh
  browser** (Chrome/Edge meng-cache error cert per sesi; hard refresh tidak cukup).
  **Firefox** punya trust store *sendiri* — mkcert hanya menambah CA ke sana bila
  tool NSS tersedia, jika tidak percayai CA-nya di Firefox secara manual.

Lihat [12 · Port](12-ports.md) untuk peta port host lengkap, dan
[09 · Kafka + Debezium](09-kafka-debezium.md) untuk stack Kafka secara mendalam.
