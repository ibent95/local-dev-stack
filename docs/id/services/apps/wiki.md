# LDS Wiki

**Profile** `wiki` · **toggle** `LDS_ENABLE_WIKI` · **image** `local/local-dev-stack/wiki-api:latest`

Wiki Markdown untuk catatan project dan runbook — halaman, pencarian, dan riwayat, tersimpan di Postgres bersama.

| | |
| --- | --- |
| **Dari host** | UI `localhost:4525` · API `localhost:4524` |
| **Dari `lds-network`** | `wiki-api:3003` |
| **UI web** | `lds-wiki.test` / `localhost:4525` |

## Mulai cepat

```bash
# buka wiki
start http://lds-wiki.test

# API
http://localhost:4524
```

## Data & reset

Data di Postgres bersama.

Reset: `./lds.sh restart wiki`

## Catatan

- `wiki-api` (3003) + `wiki-ui` (4175).
- Tempat yang tepat untuk catatan service yang sering ditanyakan ulang.

- Bootstrap DB menjalankan `wiki-init` → `postgres-init` otomatis saat profile start.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
