# OpenWA (WhatsApp gateway)

**Profile** `openwa` · **toggle** `LDS_ENABLE_OPENWA` · **image** `ghcr.io/rmyndharis/openwa:latest`

Gateway API WhatsApp self-hosted untuk menguji alur pesan: scan QR sekali, lalu kirim lewat REST API.

| | |
| --- | --- |
| **Dari host** | `localhost:4507` |
| **Dari `lds-network`** | `openwa:2785` |
| **UI web** | `openwa.test` / `localhost:4507` |

## Mulai cepat

```bash
# buka dashboard dan scan QR
start http://openwa.test

# API key
API_MASTER_KEY=<key OPENWA dari .env>
```

## Data & reset

Named volume `openwa-data`; metadata di Postgres (`lds_openwa`).

Reset: `./lds.sh down openwa -v`

## Catatan

- Sesi dan media persisten di volume `openwa-data`.
- Memakai Postgres bersama (`lds_openwa`) dan Redis opsional.
- Ia terhubung ke server WhatsApp, jadi satu-satunya profile yang butuh akses internet.

- API key-nya `OPENWA_MASTER_KEY` (default dev `openwa-dev-master-key-change-me`) — ganti sebelum stack diekspos.
- Redis opsional dan mati secara default (`OPENWA_REDIS_ENABLED=false`).
- Database-nya `lds_openwa` di Postgres bersama.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
