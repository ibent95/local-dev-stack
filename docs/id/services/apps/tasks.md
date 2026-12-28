# LDS Tasks

**Profile** `tasks` · **toggle** `LDS_ENABLE_TASKS` · **image** `local/local-dev-stack/tasks-api:latest`

Board issue/task kecil untuk pekerjaan lokal — project, kolom, dan kartu, dengan Postgres bersama sebagai penyimpanan.

| | |
| --- | --- |
| **Dari host** | UI `localhost:4523` · API `localhost:4522` |
| **Dari `lds-network`** | `tasks-api:3002` |
| **UI web** | `lds-tasks.test` / `localhost:4523` |

## Mulai cepat

```bash
# buka board
start http://lds-tasks.test

# API
http://localhost:4522
```

## Data & reset

Data di Postgres bersama.

Reset: `./lds.sh restart tasks`

## Catatan

- `tasks-api` (3002) menyediakan REST API, `tasks-ui` (4173→4174) menampilkan board.
- Ia juga app contoh pada komentar job scrape Prometheus di `configs/prometheus/prometheus.yml` (`targets: ["tasks-api:3002"]`).

- Bootstrap DB menjalankan `tasks-init` → `postgres-init` otomatis saat profile start.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
