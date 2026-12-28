# 19 · Memakai service LDS dari project Anda

Semua yang ada di LDS adalah service di network Docker bersama `lds-network`.
Project memakainya dengan **bergabung ke network itu** lalu **memanggil nama
service** — tidak ada registrasi, tidak ada SDK khusus, tidak ada konfigurasi
proxy per-project.

> Setiap service punya halaman sendiri di bagian **Layanan** pada sidebar
> (toggle profile, image, URL, alamat di dalam network, kredensial, contoh
> kode). Bab ini menjelaskan model umumnya plus resep yang paling sering salah.

## 1. Dua alamat untuk setiap service

Setiap service menjawab di **dua alamat berbeda**, dan tertukar di antara
keduanya adalah kesalahan paling umum:

| Kode Anda berjalan di | Pakai | Contoh |
| --- | --- | --- |
| Komputer Anda (browser, `curl`, DBeaver, IDE, skrip di luar Docker) | port host yang dipublish, atau nama `*.test` | `localhost:4401`, `auth.test` |
| Container di `lds-network` (app, worker, cron job) | **nama service + port internal** | `postgres:5432`, `keycloak:8080` |

Port host (`4401`) dan port internal (`5432`) biasanya **angka yang berbeda** —
[`12 · Ports`](12-ports.md) memuat kedua kolom. `localhost` di dalam container
berarti container itu sendiri, bukan stack.

Tabel lengkap per service ada di bagian **Layanan**; misalnya
[PostgreSQL](services/databases/postgres.md).

## 2. Menyambungkan project

Project adalah `docker-compose.yml` biasa di samping kodenya. Dua baris yang
penting:

```yaml
services:
  app:
    build: .
    environment:
      # nama yang dibuka browser — proxy menemukan container ini otomatis
      VIRTUAL_HOST: ${APP_HOST:-myapp.test}
      VIRTUAL_PORT: "3000"
      # semua service stack bisa dipanggil dengan namanya dari sini
      DATABASE_URL: postgres://app:app@postgres:5432/app
      REDIS_URL: redis://redis:6379/0
      MEILI_URL: http://meilisearch:7700
    networks: [lds-network]

networks:
  lds-network:
    external: true
```

- `external: true` berarti ikut network yang sudah dibuat LDS. Kalau muncul
  *network lds-network declared as external, but could not be found*, LDS belum
  pernah jalan: `./lds.sh up proxy`.
- `VIRTUAL_HOST` saja cukup untuk `http://myapp.test`; service `proxy`
  menemukan container otomatis, jadi tidak perlu edit nginx atau restart LDS.
- `ports:` **tidak** diperlukan untuk container yang saling bicara. Publish
  port hanya kalau Anda ingin menembak app langsung dari host.
- Service-nya harus hidup: `./lds.sh up proxy postgres redis` (atau nyalakan
  toggle `LDS_ENABLE_*` lalu `./lds.sh up`).

Template sudah melakukan semua ini — `./lds.sh new node myapi` menghasilkan
compose yang siap jalan (lihat [`07 · Membuat project`](07-create-new-project.md)).

### Nama `*.test` dari host

Arahkan DNS/adapter ke `127.0.0.1` sekali (`./lds.sh init`), atau jalankan
`./lds.sh hosts-sync` setiap kali menambah project — hosts file tidak punya
wildcard, jadi nama baru perlu sync ulang.

## 3. Di mana kredensialnya

Semua nilai ada di `.env` di root repo dan disuntikkan oleh compose — jangan
hard-code di project. Yang biasanya dipakai:

| Variabel | Dipakai oleh |
| --- | --- |
| `MYSQL_*`, `MARIADB_*`, `POSTGRES_*`, `MSSQL_*`, `ORACLE_*` | database SQL |
| `MONGO_*` | Mongo (user root + app) |
| `MEILISEARCH_MASTER_KEY` | Meilisearch |
| `KEYCLOAK_ADMIN_PASSWORD`, `KEYCLOAK_API_CLIENT_SECRET` | Keycloak |
| `RUSTFS_ACCESS_KEY` / `RUSTFS_SECRET_KEY` | object storage kompatibel S3 |
| `KAFKA_*`, `RABBITMQ_*` | broker |

Cetak satu nilai tanpa membuka file: `grep '^POSTGRES_' .env`. Setiap halaman
service mencantumkan variabel yang dibacanya.

## 4. Resep

### Database SQL (MySQL · MariaDB · Postgres · SQL Server · Oracle)

Pakai port internal dan database/user `app` yang disiapkan saat `up`
(`mysql-init` / `POSTGRES_INIT_SPECS`):

```bash
# dari container
mysql://app:app@mysql:3306/app
postgres://app:app@postgres:5432/app
# dari host
mysql -h 127.0.0.1 -P 4400 -u app -p app
psql -h 127.0.0.1 -p 4401 -U app app
```

Database tambahan untuk app Anda: taruh SQL di `configs/postgres/init/` (jalan
saat boot pertama volume kosong), atau `CREATE DATABASE` sekali saja. Detail:
[MySQL](services/databases/mysql.md) · [Postgres](services/databases/postgres.md)
· [MSSQL](services/databases/mssql.md) · [Oracle](services/databases/oracle.md).

### Redis · Valkey · Memcached

```bash
REDIS_URL=redis://redis:6379/0          # tanpa auth: stack tidak menyetel password
VALKEY_URL=redis://valkey:6379/0
MEMCACHED_SERVERS=memcached:11211
MONGO_URL=mongodb://app:app@mongo:27017/app?authSource=app
```

User root Mongo ada di `admin` (`MONGO_ROOT_USERNAME` /
`MONGO_ROOT_PASSWORD`), user app ada di database app (`MONGO_USER` /
`MONGO_PASSWORD`).

Cache **tidak** dipakai untuk data yang tidak bisa dibangun ulang — simpan di
database. Lihat [Redis](services/databases/redis.md).

### Kafka

Dua listener memang disengaja: `kafka-broker:9092` untuk client **di dalam**
`lds-network`, `localhost:4420` untuk client di host. Dari container:

```bash
KAFKA_BROKERS=kafka-broker:9092
```

Connect worker (`connect-debezium:8083`, `connect-generic:8083`) dan Apicurio
schema registry (`schema-registry:8080`) ada di network yang sama. Panduan
lengkap: [`09 · Kafka + Debezium`](09-kafka-debezium.md).

### RabbitMQ

```bash
AMQP_URL=amqp://app:app@rabbitmq:5672/
# UI management dari host: http://localhost:4411
```

### Cassandra

Hanya CQL, internal `9042` (`cassandra:9042`); port internode tertutup. Image
upstream tidak punya authenticator, jadi user/password apa pun diterima. Lihat
[Cassandra](services/databases/cassandra.md).

### Meilisearch

```bash
MEILI_URL=http://meilisearch:7700
MEILI_MASTER_KEY=<MEILISEARCH_MASTER_KEY dari .env>
```

Autentikasi mati secara default di dev: dashboard admin di `meili.test`
terbuka tanpa login dan request tidak butuh key. Jika `MEILI_MASTER_KEY`
diaktifkan di compose, setiap request butuh `Authorization: Bearer <master key>`
(tanpa itu API menjawab `401`). Buat index sekali, lalu tulis dokumen:

```bash
K=$MEILISEARCH_MASTER_KEY
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"uid":"products","primaryKey":"id"}' http://localhost:4545/indexes
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '[{"id":1,"name":"Keyboard"}]' http://localhost:4545/indexes/products/documents
curl -X POST -H "Authorization: Bearer $K" -H 'Content-Type: application/json' \
     -d '{"q":"keybord"}' http://localhost:4545/indexes/products/search
```

Halaman: [Meilisearch](services/observability/meilisearch.md).

### Keycloak (login OIDC / OAuth2)

Satu issuer untuk semua project. Realm `lds` sudah membawa client `lds-web`
(SPA publik, PKCE) dan `lds-api` (confidential + secret) serta role `admin` /
`developer` / `viewer`; user berasal dari LLDAP.

```bash
# sisi browser — wajib memakai origin publik yang di-pin
OIDC_ISSUER=http://auth.test/realms/lds
OIDC_CLIENT_ID=lds-web
OIDC_REDIRECT_URI=http://myapp.test/auth/callback
# sisi server (JWKS, introspection, admin API) — nama internal boleh
OIDC_ISSUER_INTERNAL=http://keycloak:8080/realms/lds
OIDC_CLIENT_SECRET=<KEYCLOAK_API_CLIENT_SECRET>   # hanya untuk lds-api
```

Aturan yang menghemat waktu:

- **Validasi `iss` terhadap origin publik.** Token diterbitkan dengan
  `KEYCLOAK_PUBLIC_URL`, jadi bandingkan klaim dengan
  `http://auth.test/realms/lds` (atau `https://…` kalau TLS aktif) walaupun JWKS
  diambil lewat `keycloak:8080`.
- **Buka admin console di origin yang di-pin** (`auth.test`), bukan
  `localhost:4546`, kalau tidak pengecekan iframe third-party-cookie gagal.
- **Redirect URI baru** ditambahkan di client `lds-web` lewat admin console;
  kalau HTTPS aktif, tambahkan juga versi `https://`-nya.

Halaman: [Keycloak](services/identity/keycloak.md).

### Object storage kompatibel S3 (RustFS)

```bash
AWS_ENDPOINT_URL=http://rustfs:9000
AWS_ACCESS_KEY_ID=<RUSTFS_ACCESS_KEY>
AWS_SECRET_ACCESS_KEY=<RUSTFS_SECRET_KEY>
AWS_REGION=us-east-1
AWS_S3_FORCE_PATH_STYLE=true        # sebagian besar SDK butuh path-style di endpoint lokal
```

### Email (Mailpit)

Profile `mail` adalah SMTP catch-all dengan inbox web — tidak ada email yang
keluar dari mesin ini.

```bash
MAIL_HOST=mailpit
MAIL_PORT=1025
MAIL_FROM=dev@lds.test
# inbox: http://localhost:4513 (atau mailpit.test)
```

### Grafana: metrics, log, dan trace

Tiga kanal terpisah. Dua di antaranya tanpa konfigurasi:

| Kanal | Yang Anda lakukan | Muncul di |
| --- | --- | --- |
| **Log** | tidak ada — tulis log ke stdout/stderr | Alloy membaca semua container ke Loki: `{container="myapp"}` |
| **Metrics (pull)** | expose `/metrics`, tambah job di `configs/prometheus/prometheus.yml` | Grafana → Explore → Prometheus |
| **Trace / push metrics** | set `OTEL_EXPORTER_OTLP_ENDPOINT` | Tempo (trace), Loki, Prometheus remote-write |

```yaml
# configs/prometheus/prometheus.yml — di dalam scrape_configs
  - job_name: myapp
    static_configs:
      - targets: ["myapp:3000"]      # nama container + port internal
```

Lalu `./lds.sh restart monitoring` (file di-bind-mount; Prometheus reload saat
restart). Target yang mati hanya tampil DOWN di Status → Targets.

```bash
# di container app (atau http://localhost:4318 dari host)
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4318
OTEL_SERVICE_NAME=myapp
```

Tanpa instrumentasi apa pun, cAdvisor sudah melaporkan CPU/memori/network
**per container**, jadi pertanyaan "container mana yang makan RAM" tetap
terjawab. Halaman: [Monitoring](services/observability/monitoring.md).

### Menjelajah service dari desktop

- **DBX** (`db.test` / `:4501`) untuk SQL/NoSQL/CQL/LDAP/Kafka — koneksi stack
  sudah di-seed.
- **phpCacheAdmin** (`cache.test` / `:4500`) untuk Redis, Valkey, Memcached.

## 5. Kalau tidak bisa connect

| Gejala | Penyebab | Perbaikan |
| --- | --- | --- |
| `lookup postgres on 127.0.0.11: no such host` | container Anda tidak di `lds-network` | tambah `networks: [lds-network]` + `external: true` |
| `connection refused` ke `localhost:PORT` dari container | `localhost` adalah container itu sendiri | pakai nama service + port internal |
| `network lds-network … could not be found` | LDS belum pernah start | `./lds.sh up proxy` |
| `*.test` tidak resolve | DNS wildcard / hosts belum ada | `./lds.sh init` atau `./lds.sh hosts-sync` |
| `404` dari proxy untuk `myapp.test` | container mati, atau `VIRTUAL_HOST`/`VIRTUAL_PORT` tidak diset | cek `docker ps` dan env-nya |
| `401` dari Meilisearch | `MEILI_MASTER_KEY` aktif dan key salah/tidak dikirim | kirim `Authorization: Bearer $MEILISEARCH_MASTER_KEY` (atau biarkan auth mati) |
| Keycloak: *Timeout when waiting for 3rd party check iframe* | console dibuka di origin yang salah | pakai `KEYCLOAK_PUBLIC_URL` (`auth.test`) |
| `unauthorized` di Redis/Valkey | ada `AUTH` terkirim padahal stack tidak memakai password | hapus password dari URL/`AUTH` |

Probe cepat:

```bash
docker run --rm --network lds-network curlimages/curl -s http://postgres:5432   # harus reset, bukan "no such host"
docker compose exec app getent hosts postgres
curl -s http://localhost:4545/health        # Meilisearch
curl -s http://localhost:4533/-/ready       # Prometheus
```

## 6. Service yang belum ada di stack

Jangan membuat container ad-hoc di dalam project — tambahkan sebagai
**profile** supaya semua project (juga dashboard, hosts-sync, dan docs)
melihatnya. Daftar periksa:

1. `docker-compose.yml`: service dengan `profiles: ["<nama>"]`, image (DHI bila
   tersedia), env `${VAR:-default}`, **named volume**, **healthcheck**,
   `mem_limit`, port host di rentang `44xx`/`45xx` yang masih kosong,
   `lds-network`.
2. `.env` + `.env.example`: `LDS_ENABLE_<NAMA>=false` dan blok variabelnya.
3. `scripts/run/up.sh` **dan** `up.bat`: tambahkan `<nama>` ke daftar kanonik.
4. `configs/web/dashboard/index.php`: entri di grup yang tepat beserta port
   internalnya (dashboard melakukan ping).
5. `docs/{en,id}`: halaman di `services/<grup>/`, plus `01-overview`,
   `12-ports`, `13-profiles` (tabel toggle), `18-credits` (lisensi + versi), dan
   `CLAUDE.md`.
6. Opsional untuk database: `configs/dbx/connections.<nama>.seed.json` dan
   entri di `scripts/run/dbx-seed.sh` / `.bat`.
7. Verifikasi: `docker compose --profile <nama> config`, lalu
   `./lds.sh up <nama>`, tunggu **healthy**, dan lakukan satu round-trip nyata.

Profile `cassandra` ditambahkan persis dengan cara ini dan diff-nya bisa
dijadikan contoh.

---

Selanjutnya: buka bagian **Layanan** untuk halaman tiap profile, atau
[`12 · Ports`](12-ports.md) untuk peta port host/internal.
