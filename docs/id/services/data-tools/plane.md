# Plane

**Profile** `plane` · **toggle** `LDS_ENABLE_PLANE` · **image** `makeplane/plane-frontend:stable`

Manajemen project open-source (alternatif Jira/Linear) — stack CE vendor dengan 13 container: frontend, space, admin, live, api, celery worker/beat, migrator, dan edge Caddy.

| | |
| --- | --- |
| **Dari host** | `localhost:4543` |
| **Dari `lds-network`** | `plane-proxy:80` |
| **UI web** | `plane.test` / `localhost:4543` |

## Mulai cepat

```bash
# kunjungan pertama menjalankan wizard setup
start http://plane.test
```

## Data & reset

State di Postgres/Redis/RabbitMQ/RustFS; log Plane di named volume.

Reset: `./lds.sh down plane -v`

## Catatan

- Infrastruktur bersama: Postgres `lds_plane`, Redis DB 0, RabbitMQ, dan bucket RustFS `uploads`.
- Container edge-nya bernama `plane-proxy` — itu Caddy milik Plane, bukan `proxy` LDS.
- Migrator jalan setiap `up`; container yang selesai dibersihkan oleh hook `up`. Boot pertama butuh beberapa menit.

- Set `PLANE_SECRET_KEY` dan `PLANE_LIVE_SECRET_KEY` di `.env` sebelum instance dibagikan.
- Migrasi gagal menyisakan container one-shot untuk `docker logs lds-plane-migrator`; setelah `up` sukses container itu dihapus otomatis.
- Volume milik Plane adalah `local-dev-stack_{logs_*,proxy_*}` — `./lds.sh down plane -v` menghapusnya bersama data.

---

Kembali ke [`19 · Memakai service LDS dari project`](../../19-using-services.md) atau [peta port](../../12-ports.md).
