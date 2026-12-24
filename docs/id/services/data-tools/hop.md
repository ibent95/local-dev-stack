# Apache Hop

**Profile** `hop` · **toggle** `LDS_ENABLE_HOP` · **image** `apache/hop-web:2.18.1`

Desainer ETL web (pipeline + workflow) untuk engine Apache Hop. Project berupa folder biasa di disk, jadi pipeline tetap bisa masuk git.

| | |
| --- | --- |
| **Dari host** | `localhost:4503` |
| **Dari `lds-network`** | `hop:8080` |
| **UI web** | `hop.test` / `localhost:4503` (at `/ui`) |

## Mulai cepat

```bash
# buat folder project Hop
./lds.sh new hop orders     # -> data/hop/projects/orders, didaftarkan saat `up`

# buka desainer
start http://hop.test/ui
```

## Data & reset

Bind-mount `data/hop/`.

Reset: `./lds.sh restart hop`

## Catatan

- Dilayani di `/ui`; tanpa login; session timeout dimatikan.
- Setiap subfolder `HOP_PROJECTS_PATH` didaftarkan sebagai project oleh `hop-register` (otomatis saat `lds up hop`).
- Driver JDBC MySQL/Postgres/MariaDB/Oracle/MSSQL/Trino di-mount dari `assets/jdbc/`.
- Pipeline, workflow, koneksi, dan audit di-bind-mount di `data/hop/`.

- `/ui` **tanpa** trailing slash — `/ui/` menghasilkan 404.
- `HOP_MYSQL_DRIVER` (di `.env`) menunjuk jar Connector/J yang di-mount dari `assets/jdbc/`; MySQL satu-satunya driver yang tidak dibundel Hop. Postgres tidak perlu apa pun; MongoDB/Redis tidak punya driver JDBC.
- Config dan audit di-mount terpisah: `data/hop/config` dan `data/hop/audit`.
- Pakai image `apache/hop-web` — `apache/hop` adalah server headless dan memaksa HTTP Basic auth (`cluster`/`cluster`).

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
