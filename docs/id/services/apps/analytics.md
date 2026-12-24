# LDS Analytics

**Profile** `analytics` · **toggle** `LDS_ENABLE_ANALYTICS` · **image** `local/local-dev-stack/analytics-api:latest`

Web analytics self-hosted tanpa cookie (page view, referrer, sesi) untuk project lokal Anda — tanpa tracker pihak ketiga.

| | |
| --- | --- |
| **Dari host** | UI `localhost:4521` · API `localhost:4520` |
| **Dari `lds-network`** | `analytics-api:3001` |
| **UI web** | `lds-analytics.test` / `localhost:4521` |

## Mulai cepat

```bash
# buka dashboard
start http://lds-analytics.test

# tracker/API ada di
http://localhost:4520
```

## Data & reset

Data di Postgres bersama; tanpa volume project.

Reset: `./lds.sh restart analytics`

## Catatan

- Dua container: `analytics-api` (port 3001, menyimpan di Postgres bersama) dan `analytics-ui` (port 4173).
- Tambahkan situs di UI, lalu tempel snippet-nya ke project yang ingin diukur.

- Bootstrap DB menjalankan `analytics-init` → `postgres-init` otomatis saat profile start.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
